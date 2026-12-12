#pragma once
// Native playback over the same non-URL stream used by the document reader.
#include <winrt/Windows.Media.Core.h>
#include <winrt/Windows.Media.Playback.h>
#include <winrt/Windows.Media.h>
#include <winrt/Windows.Foundation.Collections.h>

namespace taiga_player {
using namespace winrt::Windows::Media::Playback;
using winrt::Windows::Media::Core::MediaSource;
using Surface=winrt::Windows::Graphics::DirectX::Direct3D11::IDirect3DSurface;
struct Player;
inline std::shared_ptr<Player> current; // Only accessed on the window thread.

struct Player : std::enable_shared_from_this<Player> {
  HWND window{};
  MediaPlayer media{nullptr};
  MediaSource source{nullptr};
  std::shared_ptr<taiga_document::Source> input;
  std::mutex paint;
  winrt::com_ptr<IDXGISwapChain> swap;
  Surface surface{nullptr};
  UINT width{},height{};
  static constexpr UINT Ready=WM_APP+50,Failed=WM_APP+51,Ended=WM_APP+52;
  void signal(UINT message) const {
    if(!input->stopped) PostMessageW(window,message,0,reinterpret_cast<LPARAM>(this));
  }
  void frame(MediaPlayer const& player) noexcept {
    std::unique_lock guard(paint,std::try_to_lock);
    if(!guard || input->stopped) return;
    try {
      auto session=player.PlaybackSession();
      const auto w=session.NaturalVideoWidth(), h=session.NaturalVideoHeight();
      if(!w || !h) return;
      if(w!=width || h!=height){
        surface=nullptr;
        swap=nullptr;
        const double scale=std::min(1.,1920./std::max(w,h));
        DXGI_SWAP_CHAIN_DESC desc{};
        desc.BufferDesc.Width=std::max(1u,UINT(w*scale));
        desc.BufferDesc.Height=std::max(1u,UINT(h*scale));
        desc.BufferDesc.Format=DXGI_FORMAT_B8G8R8A8_UNORM;
        desc.SampleDesc.Count=1;
        desc.BufferUsage=DXGI_USAGE_RENDER_TARGET_OUTPUT;
        desc.BufferCount=2;
        desc.OutputWindow=window;
        desc.Windowed=TRUE;
        desc.SwapEffect=DXGI_SWAP_EFFECT_DISCARD;
        winrt::com_ptr<ID3D11Device> device;
        auto create=[&](D3D_DRIVER_TYPE type) {
          return D3D11CreateDeviceAndSwapChain(nullptr,type,nullptr,D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            nullptr,0,D3D11_SDK_VERSION,&desc,swap.put(),device.put(),nullptr,nullptr);
        };
        if(FAILED(create(D3D_DRIVER_TYPE_HARDWARE))) {
          swap=nullptr;device=nullptr;
          winrt::check_hresult(create(D3D_DRIVER_TYPE_WARP));
        }
        winrt::com_ptr<IDXGISurface> buffer;
        winrt::check_hresult(swap->GetBuffer(0,__uuidof(IDXGISurface),buffer.put_void()));
        winrt::com_ptr<::IInspectable> object;
        winrt::check_hresult(CreateDirect3D11SurfaceFromDXGISurface(buffer.get(),object.put()));
        surface=object.as<Surface>();
        width=w;height=h;
      }
      player.CopyFrameToVideoSurface(surface);
      if(!input->stopped) winrt::check_hresult(swap->Present(0,0));
    } catch(...) {signal(Failed);}
  }
  void stop() noexcept {
    if(input->stopped.exchange(true)) return;
    try {if(media) media.Close();} catch(...) {}
    try {if(source) source.Close();} catch(...) {}
  }
  static LRESULT CALLBACK proc(HWND w,UINT msg,WPARAM key,LPARAM data,UINT_PTR,DWORD_PTR ref) noexcept {
    auto self=current;
    if(!self || reinterpret_cast<DWORD_PTR>(self.get())!=ref) return DefSubclassProc(w,msg,key,data);
    if(msg==WM_NCDESTROY){
      RemoveWindowSubclass(w,proc,1);
      current.reset();
      self->stop();
      return DefSubclassProc(w,msg,key,data);
    }
    if(msg==WM_CLOSE || (msg==WM_KEYDOWN && key==VK_ESCAPE)){
      DestroyWindow(w);
      return 0;
    }
    if(msg==WM_ERASEBKGND) return 1;
    if(msg==WM_PAINT){
      PAINTSTRUCT ps{};
      BeginPaint(w,&ps);
      EndPaint(w,&ps);
      return 0;
    }
    try {
      if(msg==WM_KEYDOWN && !(data & (1L<<30))){
        auto session=self->media.PlaybackSession();
        if(key==VK_SPACE){
          if(session.PlaybackState()==MediaPlaybackState::Playing) self->media.Pause();
          else self->media.Play();
          return 0;
        }
        if((key==VK_LEFT || key==VK_RIGHT) && session.CanSeek()){
          auto time=session.Position()+std::chrono::seconds(key==VK_LEFT?-10:10);
          session.Position(std::clamp(time,decltype(time)::zero(),session.NaturalDuration()));
          return 0;
        }
      }
      if(data==reinterpret_cast<LPARAM>(self.get())){
        if(msg==Ready){
          SetWindowTextW(w,L"TaigaLabs · Boşluk oynat/duraklat · ← → 10 sn · Esc kapat");
          self->media.Play();
          return 0;
        }
        if(msg==Ended){DestroyWindow(w);return 0;}
        if(msg==Failed){
          auto owner=GetWindow(w,GW_OWNER);
          DestroyWindow(w);
          MessageBoxW(owner,L"Dosya açılamadı. Bağlantı, erişim izni ve sistem kodeklerini kontrol edin.",L"TaigaSystemCloud",MB_OK|MB_ICONWARNING);
          return 0;
        }
      }
    } catch(...) {self->signal(Failed);}
    return DefSubclassProc(w,msg,key,data);
  }
  void open(HWND owner,winrt::hstring const& mime) {
    input->playback=true;
    window=CreateWindowExW(0,L"STATIC",L"TaigaLabs · Medya açılıyor…",
      WS_OVERLAPPEDWINDOW|SS_NOTIFY,CW_USEDEFAULT,CW_USEDEFAULT,960,578,
      owner,nullptr,GetModuleHandleW(nullptr),nullptr);
    if(!window || !SetWindowSubclass(window,proc,1,reinterpret_cast<DWORD_PTR>(this)))
      throw winrt::hresult_error(E_FAIL);
    auto stream=winrt::make_self<taiga_document::Stream>(input,0).as<taiga_document::IRandomAccessStream>();
    source=MediaSource::CreateFromStream(stream,mime);
    media=MediaPlayer();
    media.CommandManager().IsEnabled(false);
    media.IsVideoFrameServerEnabled(true);
    auto weak=weak_from_this();
    media.MediaFailed([weak](auto const&,auto const&){if(auto p=weak.lock())p->signal(Failed);});
    media.MediaOpened([weak](auto const&,auto const&){if(auto p=weak.lock())p->signal(Ready);});
    media.MediaEnded([weak](auto const&,auto const&){if(auto p=weak.lock())p->signal(Ended);});
    media.VideoFrameAvailable([weak](auto const& player,auto const&){if(auto p=weak.lock())p->frame(player);});
    ShowWindow(window,SW_SHOW);
    media.Source(source);
  }
};
inline bool start(HWND owner,std::shared_ptr<taiga_document::Source> input,std::string const& type){
  if(current) return false;
  static const std::set<std::string> types={"video/mp4","video/webm","video/x-matroska",
    "audio/mp4","audio/mpeg","audio/wav","audio/ogg","audio/flac"};
  if(!types.count(type)) return false;
  auto player=std::make_shared<Player>();
  player->input=std::move(input);
  current=player;
  try {player->open(owner,winrt::to_hstring(type));return true;}
  catch(...){
    player->stop();
    if(player->window) DestroyWindow(player->window);
    current.reset();
    return false;
  }
}
}
