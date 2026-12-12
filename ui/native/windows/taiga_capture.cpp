// Developed by TaigaLabs. Windows 10 1903+ explicit window or monitor choice.
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <windows.h>
#include <algorithm>
using std::min;
using std::max;
#include <commctrl.h>
#include <d3d11.h>
#include <dwmapi.h>
#include <gdiplus.h>
#include <windows.graphics.capture.interop.h>
#include <windows.graphics.directx.direct3d11.interop.h>
#include <winrt/Windows.Foundation.h>
#include <winrt/Windows.Graphics.Capture.h>
#include <winrt/Windows.Graphics.DirectX.Direct3D11.h>
#include <flutter/method_channel.h>
#include <flutter/standard_method_codec.h>
#include "taiga_audio.h"
#include "taiga_health.h"
#include "taiga_document.h"
#include "taiga_player.h"
#include <algorithm>
#include <cstdint>
#include <cstring>
#include <memory>
#include <string>
#include <vector>

#ifdef TAIGA_FFMPEG
#include <atomic>
#include <mutex>
#include <thread>
#include <chrono>
#include "taiga_codec.h"
#endif
namespace {
using namespace winrt;
using namespace winrt::Windows::Graphics::Capture;
using namespace winrt::Windows::Graphics::DirectX;
using Device = winrt::Windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
using Value = flutter::EncodableValue;
struct Action { int32_t points[4]; wchar_t text[257]; };
static_assert(sizeof(Action) == 532);
template<class F> F entry(const char* name) {
  auto module = GetModuleHandleW(L"taiga_lan.dll");
  if (!module) throw hresult_error(E_FAIL);
  const auto proc = GetProcAddress(module, name);
  if (!proc) throw hresult_error(E_FAIL);
  F f{};
  static_assert(sizeof(f) == sizeof(proc));
  std::memcpy(&f, &proc, sizeof(f));
  return f;
}
}
#ifdef TAIGA_FFMPEG
#include "taiga_sound.h"
#include "taiga_video.h"
#endif
namespace {
bool eligible(HWND w) {
  DWORD pid = 0, cloaked = 0, protection = 0;
  GetWindowThreadProcessId(w, &pid);
  return pid && pid != GetCurrentProcessId() && IsWindowVisible(w) && !IsIconic(w)
      && GetWindowTextLengthW(w) && GetAncestor(w, GA_ROOT) == w
      && SUCCEEDED(DwmGetWindowAttribute(w, DWMWA_CLOAKED, &cloaked, sizeof(cloaked)))
      && !cloaked && (!GetWindowDisplayAffinity(w, &protection) || !protection);
}
BOOL CALLBACK collect(HWND w, LPARAM ptr) {
  auto& list = *reinterpret_cast<std::vector<HWND>*>(ptr);
  if (eligible(w) && list.size() < 100) list.push_back(w);
  return TRUE;
}
HWND choose(HWND owner) {
  std::vector<HWND> list;
  list.reserve(100);
  EnumWindows(collect, reinterpret_cast<LPARAM>(&list));
  HMENU menu = CreatePopupMenu();
  if (!menu) return nullptr;
  for (size_t i = 0; i < list.size(); ++i) {
    wchar_t title[160]{};
    GetWindowTextW(list[i], title, 160);
    AppendMenuW(menu, MF_STRING, i + 1, title);
  }
  POINT p{};
  GetCursorPos(&p);
  const UINT n = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY, p.x, p.y, 0, owner, nullptr);
  DestroyMenu(menu);
  return n && n <= list.size() ? list[n - 1] : nullptr;
}

// Only standard controls belonging to the chosen foreground window. Never
// inject global input, shortcuts, control characters or elevated commands.
void apply(HWND w, const Action& a, int width, int height) {
  if (GetForegroundWindow() != w || !eligible(w) || !IsWindowEnabled(w)) return;
  if (a.text[0]) {
    GUITHREADINFO gui{};
    gui.cbSize = sizeof(gui);
    if (!GetGUIThreadInfo(GetWindowThreadProcessId(w, nullptr), &gui)) return;
    const HWND edit = gui.hwndFocus;
    wchar_t name[32]{};
    if (!edit || !IsChild(w, edit) || !GetClassNameW(edit, name, 32) ||
        _wcsicmp(name, L"Edit") != 0 ||
        (GetWindowLongPtrW(edit, GWL_STYLE) & (ES_PASSWORD | ES_READONLY))) return;
    for (const auto ch : a.text) {
      if (!ch || ch < 32 || GetForegroundWindow() != w || !IsChild(w, edit)) break;
      PostMessageW(edit, WM_CHAR, static_cast<WPARAM>(ch), 1);
    }
    return;
  }
  RECT bounds{};
  if (FAILED(DwmGetWindowAttribute(w, DWMWA_EXTENDED_FRAME_BOUNDS, &bounds, sizeof(bounds))) ||
      bounds.right - bounds.left != width || bounds.bottom - bounds.top != height) return;
  auto point = [&](int i) {
    return POINT{bounds.left + MulDiv(width, a.points[i], 10000),
                 bounds.top + MulDiv(height, a.points[i+1], 10000)};
  };
  POINT start = point(0), end = point(2);
  HWND child = WindowFromPoint(start);
  if (!child || WindowFromPoint(end) != child || GetAncestor(child, GA_ROOT) != w) return;
  DWORD owner = 0, target = 0;
  GetWindowThreadProcessId(w, &owner);
  GetWindowThreadProcessId(child, &target);
  if (owner != target) return;
  RECT client{};
  if (!GetClientRect(child, &client) || !ScreenToClient(child, &start) ||
      !ScreenToClient(child, &end) || !PtInRect(&client, start) || !PtInRect(&client, end)) return;
  PostMessageW(child, WM_LBUTTONDOWN, MK_LBUTTON, MAKELPARAM(start.x, start.y));
  if (start.x != end.x || start.y != end.y)
    PostMessageW(child, WM_MOUSEMOVE, MK_LBUTTON, MAKELPARAM(end.x, end.y));
  PostMessageW(child, WM_LBUTTONUP, 0, MAKELPARAM(end.x, end.y));
}

struct Capture {
  HWND target{}, banner{};
  DWORD pid{};
  bool live = false;
  ULONGLONG last = 0;
  ULONG quality = 68;
  ULONG_PTR gdip{};
  com_ptr<ID3D11Device> gpu;
  com_ptr<ID3D11DeviceContext> context;
  com_ptr<ID3D11Texture2D> staging;
  GraphicsCaptureItem item{nullptr};
  Direct3D11CaptureFramePool pool{nullptr};
  GraphicsCaptureSession session{nullptr};
  int width{}, height{};
  uint8_t (*begin)(const char*, uint8_t) = entry<decltype(begin)>("taiga_cast_begin");
  uint8_t (*frame)(const void*, size_t) = entry<decltype(frame)>("taiga_cast_frame");
  int (*poll)(Action*) = entry<decltype(poll)>("taiga_cast_poll");
  void (*stop)() = entry<decltype(stop)>("taiga_cast_stop");
  int fps=0;
  HMONITOR monitor{};
#ifdef TAIGA_FFMPEG
  std::thread worker,sound_worker;
  std::atomic<bool> running{false};
  int limit=720;
  bool hevc=false;
  unsigned vendor=0;
  std::unique_ptr<taiga::Encoder> encoder;
  uint8_t (*packet)(const void*,size_t)=entry<decltype(packet)>("taiga_video_packet");
  int (*feedback)()=entry<decltype(feedback)>("taiga_video_feedback");

  void stream() noexcept {
    try {
      winrt::init_apartment(winrt::apartment_type::multi_threaded);
      auto start=GetTickCount64(),last_viewer=start,check=start;
      bool joined=false,force=false;
      int pressure=0,level=0,stable=0;
      auto changed=start;
      auto next=std::chrono::steady_clock::now();
      while (running) {
        const auto now=GetTickCount64();
        if (now-check>=500) {
          int status=feedback();
          if (status<0) break;
          if (status>0) last_viewer=now;
          if (now-last_viewer>=30000) break;
          if (status>0 && !joined) force=true;
          joined=status>0;
          if (status==2) {pressure=std::min(pressure+1,3); force=true;}
          else if (pressure>0 && status==1) --pressure;
          stable=status==1?stable+1:0;
          int next_level=level;
          if(joined && changed+4000<=now) {
            if(pressure>=2 && level<2) ++next_level;
            else if(stable>=24 && level>0) --next_level;
          }
          if(next_level!=level) {
            // Open before replacing so an exhausted GPU session budget
            // cannot tear down the current encoder.
            try {
              auto replacement=std::make_unique<taiga::Encoder>();
              int pixels=next_level==0?limit:next_level==1?std::min(limit,1080):720;
              replacement->begin(width,height,pixels,fps,hevc,vendor,100-next_level*30);
              encoder.swap(replacement);
              level=next_level;
              start=now;
              force=true;
            } catch(...) {}
            pressure=stable=0;
            changed=now;
          }
          check=now;
        }
        if (!encoder->ready && now-start>8000) break;
        if (joined || !encoder->ready) {
          auto fresh=pool.TryGetNextFrame();
          if (fresh) {
            if (auto newer=pool.TryGetNextFrame()) fresh=newer;
            if (fresh.ContentSize().Width!=width || fresh.ContentSize().Height!=height) break;
            copy(fresh);
          }
          // A static desktop may not produce another frame when a viewer joins.
          if (staging && (fresh || force || now-last>=250)) {
            D3D11_MAPPED_SUBRESOURCE pixels{};
            check_hresult(context->Map(staging.get(),0,D3D11_MAP_READ,0,&pixels));
            try {
              encoder->encode(static_cast<const uint8_t*>(pixels.pData),int(pixels.RowPitch),height,force,
                [this](const auto& bytes) { taiga::require(running && packet(bytes.data(),bytes.size())); });
            } catch (...) { context->Unmap(staging.get(),0); throw; }
            context->Unmap(staging.get(),0);
            last=now; force=false;
          }
        }
        auto delay=std::chrono::microseconds(1000000*(1+pressure)/fps);
        next=std::max(next+delay,std::chrono::steady_clock::now());
        std::this_thread::sleep_until(next);
      }
    } catch (...) {}
    encoder.reset();
    running=false;
  }
#endif
  ~Capture() {
#ifdef TAIGA_FFMPEG
    running=false;
#endif
    if (live) stop();
#ifdef TAIGA_FFMPEG
    if (worker.joinable()) worker.join();
    if (sound_worker.joinable()) sound_worker.join();
#endif
    if (banner) DestroyWindow(banner);
    try { if (session) session.Close(); if (pool) pool.Close(); } catch (...) {}
    if (gdip) Gdiplus::GdiplusShutdown(gdip);
  }
  void setup(HWND w) {
    target = w;
    GetWindowThreadProcessId(w, &pid);
    Gdiplus::GdiplusStartupInput startup;
    if (Gdiplus::GdiplusStartup(&gdip, &startup, nullptr) != Gdiplus::Ok) throw hresult_error(E_FAIL);
    auto factory = get_activation_factory<GraphicsCaptureItem, IGraphicsCaptureItemInterop>();
    if (monitor) check_hresult(factory->CreateForMonitor(monitor,guid_of<GraphicsCaptureItem>(),put_abi(item)));
    else check_hresult(factory->CreateForWindow(w, guid_of<GraphicsCaptureItem>(), put_abi(item)));
    const auto size = item.Size();
    width = size.Width; height = size.Height;
    if (width < 1 || height < 1 || width > 8192 || height > 8192) throw hresult_error(E_INVALIDARG);
    for (auto driver : {D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP}) {
      if (SUCCEEDED(D3D11CreateDevice(nullptr, driver, nullptr, D3D11_CREATE_DEVICE_BGRA_SUPPORT,
          nullptr, 0, D3D11_SDK_VERSION, gpu.put(), nullptr, context.put()))) break;
    }
    if (!gpu) throw hresult_error(E_FAIL);
    auto dxgi = gpu.as<IDXGIDevice>();
#ifdef TAIGA_FFMPEG
    if (fps) {
      com_ptr<IDXGIAdapter> adapter;
      DXGI_ADAPTER_DESC desc{};
      check_hresult(dxgi->GetAdapter(adapter.put()));
      check_hresult(adapter->GetDesc(&desc));
      vendor=desc.VendorId;
      encoder=std::make_unique<taiga::Encoder>();
      encoder->begin(width,height,limit,fps,hevc,vendor);
    }
#endif
    com_ptr<::IInspectable> inspectable;
    check_hresult(CreateDirect3D11DeviceFromDXGIDevice(dxgi.get(), inspectable.put()));
    pool = Direct3D11CaptureFramePool::CreateFreeThreaded(inspectable.as<Device>(),
        DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, size);
    session = pool.CreateCaptureSession(item);
  }
  bool jpeg(const D3D11_MAPPED_SUBRESOURCE& map) {
    Gdiplus::Bitmap src(width, height, static_cast<int>(map.RowPitch),
                        PixelFormat32bppRGB, static_cast<BYTE*>(map.pData));
    const double scale = std::min(1.0, 1152.0 / std::max(width, height));
    int x = std::max(1, static_cast<int>(width * scale));
    int y = std::max(1, static_cast<int>(height * scale));
    Gdiplus::Bitmap dst(x, y, PixelFormat24bppRGB);
    {
      Gdiplus::Graphics draw(&dst);
      if (draw.DrawImage(&src, 0, 0, x, y) != Gdiplus::Ok) return false;
    }
    const CLSID jpeg_id = {0x557cf401,0x1a04,0x11d3,{0x9a,0x73,0x00,0x00,0xf8,0x1e,0xf3,0x2e}};
    com_ptr<IStream> stream;
    STATSTG info{};
    Gdiplus::EncoderParameters options{};
    options.Count = 1;
    options.Parameter[0].Guid = Gdiplus::EncoderQuality;
    options.Parameter[0].Type = Gdiplus::EncoderParameterValueTypeLong;
    options.Parameter[0].NumberOfValues = 1;
    options.Parameter[0].Value = &quality;
    for (;;) {
      stream = nullptr;
      check_hresult(CreateStreamOnHGlobal(nullptr, TRUE, stream.put()));
      if (dst.Save(stream.get(), &jpeg_id, &options) != Gdiplus::Ok) return false;
      check_hresult(stream->Stat(&info, STATFLAG_NONAME));
      if (info.cbSize.QuadPart <= 650000) break;
      if (quality <= 32) return false;
      quality = std::max(32UL, quality - 18UL);
    }
    if (info.cbSize.QuadPart > 180000) quality = std::max(32UL, quality - 8UL);
    else if (info.cbSize.QuadPart < 90000) quality = std::min(76UL, quality + 2UL);
    HGLOBAL block{};
    check_hresult(GetHGlobalFromStream(stream.get(), &block));
    void* pixels = GlobalLock(block);
    if (!pixels) return false;
    const bool accepted = frame(pixels, info.cbSize.LowPart) != 0;
    GlobalUnlock(block);
    return accepted;
  }
  void copy(const Direct3D11CaptureFrame& next) {
    auto access = next.Surface().as<::Windows::Graphics::DirectX::Direct3D11::IDirect3DDxgiInterfaceAccess>();
    com_ptr<ID3D11Texture2D> source;
    check_hresult(access->GetInterface(__uuidof(ID3D11Texture2D), source.put_void()));
    if (!staging) {
      D3D11_TEXTURE2D_DESC d{};
      source->GetDesc(&d);
      d.Usage = D3D11_USAGE_STAGING;
      d.CPUAccessFlags = D3D11_CPU_ACCESS_READ;
      d.BindFlags = d.MiscFlags = 0;
      check_hresult(gpu->CreateTexture2D(&d, nullptr, staging.put()));
    }
    context->CopyResource(staging.get(), source.get());
  }
  bool tick() {
    DWORD current{};
    GetWindowThreadProcessId(target, &current);
    if (!IsWindowVisible(banner)) return false;
    if (monitor) {
      MONITORINFO m{};
      m.cbSize=sizeof(m);
      if (!GetMonitorInfoW(monitor,&m)) return false;
    } else if (pid != current || !eligible(target)) return false;
    HDESK desktop=OpenInputDesktop(0,FALSE,DESKTOP_READOBJECTS);
    if (!desktop) return false;
    CloseDesktop(desktop);
    Action action{};
    const auto status = poll(&action);
    if (status < 0) return false;
    if (status == 1) apply(target, action, width, height);
#ifdef TAIGA_FFMPEG
    if (fps) return running;
#endif
    if (GetTickCount64() - last < 500) return true;
    last = GetTickCount64();
    auto next = pool.TryGetNextFrame();
    if (!next) return true;
    // Prefer the newest buffered frame.
    if (auto newer = pool.TryGetNextFrame()) next = newer;
    if (next.ContentSize().Width != width || next.ContentSize().Height != height) return false;
    copy(next);
    D3D11_MAPPED_SUBRESOURCE map{};
    check_hresult(context->Map(staging.get(), 0, D3D11_MAP_READ, 0, &map));
    const bool ok = jpeg(map);
    context->Unmap(staging.get(), 0);
    return ok;
  }
};

std::unique_ptr<Capture> current;
LRESULT CALLBACK banner_proc(HWND w, UINT msg, WPARAM a, LPARAM b, UINT_PTR, DWORD_PTR) {
  if (current && w == current->banner) {
    if (msg == WM_APP+30) { SetWindowTextW(w,L"TaigaLabs · Ses açılamadı · DURDUR"); return 0; }
    if (msg == WM_CLOSE || msg == WM_LBUTTONDOWN) { current.reset(); return 0; }
    if (msg == WM_TIMER) {
      try { if (!current->tick()) current.reset(); } catch (...) { current.reset(); }
      return 0;
    }
  }
  return DefSubclassProc(w, msg, a, b);
}
bool start(HWND owner, const std::string& peer, bool interactive, const flutter::EncodableMap& args) {
  if (current || peer.size() != 64 || !GraphicsCaptureSession::IsSupported()) return false;
  auto c = std::make_unique<Capture>();
  const auto rate=args.find(Value("fps"));
  if (rate!=args.end()) c->fps=std::get<int32_t>(rate->second);
  if (c->fps) {
#ifdef TAIGA_FFMPEG

    c->limit=std::get<int32_t>(args.at(Value("resolution")));
    c->hevc=std::get<bool>(args.at(Value("hevc")));
    if (std::get<bool>(args.at(Value("monitor")))) {
      if(interactive) return false;
      c->monitor=MonitorList{}.choose(owner);
      if (!c->monitor) return false;
    }
#else
    return false;
#endif
  }
  HWND target = c->monitor?nullptr:choose(owner);
  if (!c->monitor && (!target || !eligible(target))) return false;
  c->setup(target);
  std::wstring title = interactive ? L"TaigaLabs · Kontrol · " : L"TaigaLabs · İzleme · ";
  title += to_hstring(peer.substr(0, 10)).c_str();
  const bool sound=c->fps && std::get<bool>(args.at(Value("sound")));
  if(sound) title+=L" · Sistem sesi";
  title += L" · DURDUR";
  c->banner = CreateWindowExW(WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
      L"BUTTON", title.c_str(), WS_POPUP | WS_VISIBLE | BS_PUSHBUTTON, 20, 20, 420, 48,
      nullptr, nullptr, GetModuleHandleW(nullptr), nullptr);
  if (!c->banner || !SetWindowSubclass(c->banner, banner_proc, 1, 0) ||
      !SetTimer(c->banner, 1, 100, nullptr)) return false;
  c->live = c->begin(peer.data(), interactive ? 1 : 0) != 0;
  if (!c->live) return false;
  c->session.StartCapture();
#ifdef TAIGA_FFMPEG
  if (c->fps) {
    c->running=true;
    if(sound) {
      const auto serial=entry<uint64_t (*)(const char*)>("taiga_sound_begin")(peer.data());
      if(!serial) return false;
      c->sound_worker=std::thread(system_sound,serial,std::ref(c->running),c->banner);
    }
    c->worker=std::thread(&Capture::stream,c.get());
  }
#endif
  current = std::move(c);
  return true;
}
} // namespace

void RegisterTaigaCapture(flutter::BinaryMessenger* messenger, HWND owner) {
#ifdef TAIGA_FFMPEG
  video_input=std::make_unique<flutter::MethodChannel<Value>>(messenger,"taiga/video-input",&flutter::StandardMethodCodec::GetInstance());
#endif
  flutter::MethodChannel<Value> channel(messenger, "taiga/platform",
                                      &flutter::StandardMethodCodec::GetInstance());
  channel.SetMethodCallHandler([owner](const auto& call, auto result) {
    try {
      if(call.method_name()=="cancelPdf"){
        if(taiga_document::active) taiga_document::active->stopped=true;
        result->Success(Value(true));
        return;
      }
      if(call.method_name()=="pdfPage" || call.method_name()=="playFile"){
        if(GetForegroundWindow()!=owner || !call.arguments() || taiga_document::active){
          result->Error("pdf","Ön planda tek belge açılabilir");return;
        }
        const auto& args=std::get<flutter::EncodableMap>(*call.arguments());
        auto input=std::make_shared<taiga_document::Source>();
        input->request=std::get<std::string>(args.at(Value("request")));
        auto bytes=args.at(Value("bytes")).LongValue();
        auto index=args.at(Value("page")).LongValue();
        if(bytes<=0 || index<0 || index>UINT32_MAX || input->request.size()>=16384){
          result->Error("pdf","Geçersiz belge");return;
        }
        input->length=static_cast<uint64_t>(bytes);
        input->read=entry<taiga_document::Read>("taiga_read_media");
        if(call.method_name()=="playFile"){
          result->Success(Value(taiga_player::start(owner,input,std::get<std::string>(args.at(Value("type"))))));
          return;
        }
        taiga_document::active=input;
        taiga_document::page(input,static_cast<uint32_t>(index),std::move(result));
        return;
      }
      if(call.method_name()=="runningApps" || call.method_name()=="adapters"){
        if(GetForegroundWindow()!=owner){result->Error("focus","Pencere önde olmalı");return;}
        result->Success(call.method_name()=="runningApps"?taiga_health::running():taiga_health::adapters());
        return;
      }
      if (call.method_name()=="audioMixer" || call.method_name()=="audioSet" ||
          call.method_name()=="mediaVolume" || call.method_name()=="mediaMuted" ||
          call.method_name()=="mediaKey") {
        if (GetForegroundWindow()!=owner) {result->Error("focus","Pencere önde olmalı");return;}
        if (call.method_name()=="audioMixer") { result->Success(taiga_audio::mixer());return; }
        if (call.method_name()=="mediaMuted") {
          BOOL muted{};
          check_hresult(taiga_audio::master()->GetMute(&muted));
          result->Success(Value(bool(muted)));return;
        }
        if (!call.arguments()) {result->Error("media","Eksik işlem");return;}
        const auto& args=std::get<flutter::EncodableMap>(*call.arguments());
        if (call.method_name()=="audioSet") result->Success(taiga_audio::mixer(&args));
        else if (call.method_name()=="mediaVolume")
          result->Success(Value(taiga_audio::step(std::get<int32_t>(args.at(Value("direction"))))));
        else {
          auto action=std::get<std::string>(args.at(Value("action")));
          taiga_audio::media(action,std::move(result));
        }
      } else if (call.method_name() == "videoAvailable") {
#ifdef TAIGA_FFMPEG
        result->Success(Value(true));
#else
        result->Success(Value(false));
#endif
#ifdef TAIGA_FFMPEG
      } else if (call.method_name()=="viewVideo" && call.arguments()) {
        const auto& args=std::get<flutter::EncodableMap>(*call.arguments());
        result->Success(Value(watch_video(owner,std::get<std::string>(args.at(Value("peer"))),std::get<bool>(args.at(Value("listen"))))));
#endif
      } else if (call.method_name() == "stopProjection") {
        current.reset();
        result->Success();
      } else if (call.method_name() == "project" && call.arguments()) {
        const auto& args = std::get<flutter::EncodableMap>(*call.arguments());
        result->Success(Value(start(owner, std::get<std::string>(args.at(Value("peer"))),
                                    std::get<bool>(args.at(Value("pointer"))),args)));
      } else result->NotImplemented();
    } catch (...) { if (result) result->Error("native", "Windows işlemi gerçekleştirilemedi"); }
  });
}
