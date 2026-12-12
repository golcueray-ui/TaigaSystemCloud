#pragma once
// Tether capture/windows.rs, Nick Chapman 2026, MIT (engine/licenses/Tether-MIT.txt).
// TaigaLabs WASAPI loopback port. Never activates a capture endpoint.
#include <audioclient.h>
#include <mmsystem.h>
#include <mmreg.h>
#include <array>
namespace {
using Mixer = uint8_t (*)(uint64_t,uint32_t,uint32_t,uint32_t,const uint8_t*,size_t);
using Interested = uint8_t (*)(uint64_t,const uint8_t*);

struct Loopback {
  winrt::com_ptr<IAudioClient> client;
  winrt::com_ptr<IAudioCaptureClient> reader;
  UINT32 align=0;
  Mixer mix=entry<Mixer>("taiga_sound_mix");

  void open(uint64_t serial) {
    winrt::com_ptr<IMMDevice> dev;
    winrt::check_hresult(taiga_audio::devices()->GetDefaultAudioEndpoint(eRender,eMultimedia,dev.put()));
    client=taiga_audio::activate<IAudioClient>(dev.get());
    WAVEFORMATEX* raw=nullptr;
    winrt::check_hresult(client->GetMixFormat(&raw));
    std::unique_ptr<WAVEFORMATEX,decltype(&CoTaskMemFree)> format(raw,CoTaskMemFree);
    if(!raw) throw winrt::hresult_error(E_FAIL);
    unsigned tag=raw->wFormatTag;
    if(tag==WAVE_FORMAT_EXTENSIBLE) {
      if(raw->cbSize<sizeof(WAVEFORMATEXTENSIBLE)-sizeof(WAVEFORMATEX))
        throw winrt::hresult_error(E_INVALIDARG);
      const auto ext=reinterpret_cast<const WAVEFORMATEXTENSIBLE*>(raw);
      GUID expected={ext->SubFormat.Data1,0,0x10,{0x80,0,0,0xaa,0,0x38,0x9b,0x71}};
      if(ext->SubFormat!=expected || ext->Samples.wValidBitsPerSample!=raw->wBitsPerSample)
        throw winrt::hresult_error(E_INVALIDARG);
      tag=expected.Data1;
    }
    const auto bits=raw->wBitsPerSample;
    unsigned kind=tag==WAVE_FORMAT_IEEE_FLOAT && bits==32 ? 1u :
      tag==WAVE_FORMAT_PCM && bits==16 ? 2u : tag==WAVE_FORMAT_PCM && bits==32 ? 3u : 0u;
    align=raw->nBlockAlign;
    if(!kind || align!=unsigned(raw->nChannels)*bits/8 ||
        !mix(serial,kind,raw->nChannels,raw->nSamplesPerSec,nullptr,0))
      throw winrt::hresult_error(E_INVALIDARG);
    winrt::check_hresult(client->Initialize(AUDCLNT_SHAREMODE_SHARED,
      AUDCLNT_STREAMFLAGS_LOOPBACK,2000000,0,raw,nullptr));
    winrt::check_hresult(client->GetService(__uuidof(IAudioCaptureClient),reader.put_void()));
    winrt::check_hresult(client->Start());
  }
  void pump(uint64_t serial) {
    for(int n=0;n<8;++n) {
      UINT32 frames=0;
      winrt::check_hresult(reader->GetNextPacketSize(&frames));
      if(!frames) return;
      BYTE* data=nullptr;
      DWORD flags=0;
      auto result=reader->GetBuffer(&data,&frames,&flags,nullptr,nullptr);
      if(result==AUDCLNT_S_BUFFER_EMPTY) return;
      winrt::check_hresult(result);
      if(data && !(flags&AUDCLNT_BUFFERFLAGS_SILENT))
        mix(serial,0,0,0,data,size_t(frames)*align);
      winrt::check_hresult(reader->ReleaseBuffer(frames));
    }
  }
  ~Loopback(){ if(client) client->Stop(); }
};

inline void system_sound(uint64_t serial,std::atomic<bool>& running,HWND banner) noexcept {
  try {
    winrt::init_apartment(winrt::apartment_type::multi_threaded);
    const auto interested=entry<Interested>("taiga_sound_pcm");
    std::unique_ptr<Loopback> capture;
    while(running) {
      if(!interested(serial,nullptr)) {
        capture.reset();
        Sleep(100);
        continue;
      }
      if(!capture) {
        capture=std::make_unique<Loopback>();
        capture->open(serial);
      }
      capture->pump(serial);
      Sleep(6);
    }
  } catch(...) { PostMessageW(banner,WM_APP+30,0,0); }
}

// Four fixed output buffers. Do not block the decoder on a busy sound card.
struct Speaker {
  HWAVEOUT output=nullptr;
  std::array<WAVEHDR,4> buffers{};
  std::array<std::array<char,960>,4> data{};
  bool initialized=false;
  void write(const uint8_t* samples) {
    if(!initialized) {
      initialized=true;
      WAVEFORMATEX fmt{WAVE_FORMAT_PCM,1,48000,96000,2,16,0};
      if(waveOutOpen(&output,WAVE_MAPPER,&fmt,0,0,CALLBACK_NULL)!=MMSYSERR_NOERROR)
        throw winrt::hresult_error(E_FAIL);
    }
    for(size_t i=0;i<buffers.size();++i) {
      auto& hdr=buffers[i];
      if(hdr.dwFlags&WHDR_INQUEUE) continue;
      hdr.lpData=data[i].data();
      hdr.dwBufferLength=960;
      std::memcpy(hdr.lpData,samples,960);
      if(!(hdr.dwFlags&WHDR_PREPARED) && waveOutPrepareHeader(output,&hdr,sizeof(hdr))!=MMSYSERR_NOERROR)
        throw winrt::hresult_error(E_FAIL);
      if(waveOutWrite(output,&hdr,sizeof(hdr))!=MMSYSERR_NOERROR)
        throw winrt::hresult_error(E_FAIL);
      return;
    }
  }
  ~Speaker(){
    if(output) {
      waveOutReset(output);
      for(auto& hdr:buffers) if(hdr.dwFlags&WHDR_PREPARED)
        waveOutUnprepareHeader(output,&hdr,sizeof(hdr));
      waveOutClose(output);
    }
  }
};
}
