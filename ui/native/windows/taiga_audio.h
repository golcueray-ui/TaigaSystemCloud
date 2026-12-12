#pragma once
// Copyright (c) 2026 Ersin KOÇ. MIT, engine/licenses/PhoneBox-MIT.txt.
// TaigaLabs port of PhoneBox AudioControl.cs and ControlDeck.Native.cs.
// No persistent COM sessions, polling, microphone capture or process enumeration.
#include <mmdeviceapi.h>
#include <endpointvolume.h>
#include <audiopolicy.h>
#include <winrt/Windows.Media.Control.h>
#include <cmath>
namespace taiga_audio {
using winrt::check_hresult;
using winrt::com_ptr;
using V=flutter::EncodableValue;
using Map=flutter::EncodableMap;
using Rows=flutter::EncodableList;
struct Text {
  LPWSTR value=nullptr;
  ~Text(){CoTaskMemFree(value);}
  std::string get() const {return value ? winrt::to_string(winrt::hstring(value)):std::string{};}
};
inline std::string process_name(DWORD pid) {
  if (!pid) return "Sistem sesleri";
  HANDLE process=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,FALSE,pid);
  if (process) {
    wchar_t path[1024]{};
    DWORD n=1024;
    BOOL ok=QueryFullProcessImageNameW(process,0,path,&n);
    CloseHandle(process);
    if (ok) {
      std::wstring name(path,n);
      return winrt::to_string(winrt::hstring(name.substr(name.find_last_of(L"\\/")+1)));
    }
  }
  return "PID "+std::to_string(pid);
}
inline com_ptr<IMMDeviceEnumerator> devices(){
  com_ptr<IMMDeviceEnumerator> out;
  check_hresult(CoCreateInstance(__uuidof(MMDeviceEnumerator),nullptr,CLSCTX_INPROC_SERVER,
      __uuidof(IMMDeviceEnumerator),out.put_void()));
  return out;
}
template<class T> com_ptr<T> activate(IMMDevice* d) {
  com_ptr<T> out;
  check_hresult(d->Activate(__uuidof(T),CLSCTX_ALL,nullptr,out.put_void()));
  return out;
}
inline V mixer(const Map* change=nullptr) {
  auto en=devices();
  Rows rows;
  std::string target;
  int level=0;
  bool mute=false,setMute=false;
  if(change){
    target=std::get<std::string>(change->at(V("id")));
    setMute=change->count(V("mute"))>0;
    if(setMute) mute=std::get<bool>(change->at(V("mute")));
    else {
      level=std::get<int32_t>(change->at(V("volume")));
      if(level<0 || level>100) return V(false);
    }
  }
  auto row=[&](const std::string& id,const std::string& name,float levelNow,BOOL silent,bool mic){
    rows.emplace_back(Map{{V("id"),V(id)},{V("name"),V(name)},{V("mic"),V(mic)},
      {V("volume"),V(int32_t(std::lround(levelNow*100)))},{V("mute"),V(bool(silent))}});
  };
  for(auto flow:{eRender,eCapture}){
    com_ptr<IMMDevice> d;
    if(FAILED(en->GetDefaultAudioEndpoint(flow,eMultimedia,d.put()))) continue;
    Text device;
    if(FAILED(d->GetId(&device.value))) continue;
    const bool mic=flow==eCapture;
    const auto id=std::string(mic?"mic/":"output/")+device.get();
    auto volume=activate<IAudioEndpointVolume>(d.get());
    if(change && id==target) {
      if(mic && !setMute) return V(false);
      return V(SUCCEEDED(setMute?volume->SetMute(mute,nullptr):
                    volume->SetMasterVolumeLevelScalar(float(level)/100.0f,nullptr)));
    }
    if(!change){
      float v{}; BOOL muted{};
      if(SUCCEEDED(volume->GetMasterVolumeLevelScalar(&v)) && SUCCEEDED(volume->GetMute(&muted)))
        row(id,mic?"Varsayılan mikrofon":"Ana ses",v,muted,mic);
    }
    if (mic) continue;
    auto manager=activate<IAudioSessionManager2>(d.get());
    com_ptr<IAudioSessionEnumerator> all;
    check_hresult(manager->GetSessionEnumerator(all.put()));
    int count=0; check_hresult(all->GetCount(&count));
    for(int i=0;i<std::min(count,128);++i){
      com_ptr<IAudioSessionControl> control;
      if(FAILED(all->GetSession(i,control.put()))) continue;
      auto session=control.try_as<IAudioSessionControl2>();
      auto simple=control.try_as<ISimpleAudioVolume>();
      AudioSessionState state{}; Text key;
      if(!session || !simple || FAILED(session->GetState(&state)) || state==AudioSessionStateExpired ||
         FAILED(session->GetSessionInstanceIdentifier(&key.value))) continue;
      auto instance="app/"+key.get();
      if(change) {
        if(instance==target) return V(SUCCEEDED(setMute?simple->SetMute(mute,nullptr):
                         simple->SetMasterVolume(float(level)/100.0f,nullptr)));
        continue;
      }
      DWORD pid{}; float v{}; BOOL muted{};
      if(SUCCEEDED(session->GetProcessId(&pid)) && SUCCEEDED(simple->GetMasterVolume(&v)) &&
         SUCCEEDED(simple->GetMute(&muted))) row(instance,process_name(pid),v,muted,false);
    }
  }
  return change ? V(false): V(rows);
}
inline com_ptr<IAudioEndpointVolume> master(){
  com_ptr<IMMDevice> d;
  check_hresult(devices()->GetDefaultAudioEndpoint(eRender,eMultimedia,d.put()));
  return activate<IAudioEndpointVolume>(d.get());
}
inline bool step(int direction){
  if(direction!=1 && direction!=-1) return false;
  auto volume=master(); float current{};
  check_hresult(volume->GetMasterVolumeLevelScalar(&current));
  return SUCCEEDED(volume->SetMasterVolumeLevelScalar(std::clamp(current+float(direction)*0.05f,0.f,1.f),nullptr));
}
inline winrt::fire_and_forget media(std::string action,std::unique_ptr<flutter::MethodResult<V>> result){
  using namespace winrt::Windows::Media::Control;
  bool ok=false;
  try {
    auto manager=co_await GlobalSystemMediaTransportControlsSessionManager::RequestAsync();
    if(auto player=manager.GetCurrentSession()){
      if(action=="play") ok=co_await player.TryPlayAsync();
      if(action=="pause") ok=co_await player.TryPauseAsync();
      if(action=="next") ok=co_await player.TrySkipNextAsync();
      if(action=="previous") ok=co_await player.TrySkipPreviousAsync();
    }
  } catch(...) {}
  result->Success(V(ok));
}
}
