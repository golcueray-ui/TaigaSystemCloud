// Included by the WGC adapter, only when an external shared FFmpeg SDK is selected.
namespace {
using VideoRender = uint8_t (*)(const uint8_t*,size_t);
using ReceiveVideo = uint8_t (*)(const char*,VideoRender);
struct VideoWindow {
  HWND window{};
  std::atomic<bool> closed{false}, ended{false};
  std::thread reader;
  std::mutex lock;
  std::unique_ptr<taiga::Decoder> decoder;
  taiga::Bytes pixels;
  int width=0,height=0;
  static thread_local VideoWindow* active;

  static uint8_t consume(const uint8_t* bytes,size_t len) noexcept {
    auto* self=active;
    if (!self || self->closed) return 0;
    if (!bytes) return 1;
    try {
      self->decoder->consume(bytes,len,[self](const auto& image) {
        std::lock_guard<std::mutex> guard(self->lock);
        if (self->closed) return;
        self->width=self->decoder->w;
        self->height=self->decoder->h;
        self->pixels=image;
        InvalidateRect(self->window,nullptr,FALSE);
      });
      return 1;
    } catch (...) { return 0; }
  }
  void paint() {
    PAINTSTRUCT ps{};
    HDC dc=BeginPaint(window,&ps);
    RECT rect{};
    GetClientRect(window,&rect);
    FillRect(dc,&rect,static_cast<HBRUSH>(GetStockObject(BLACK_BRUSH)));
    {
      std::lock_guard<std::mutex> guard(lock);
      if (!pixels.empty()) {
        BITMAPINFO bi{};
        bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER);
        bi.bmiHeader.biWidth=width;
        bi.bmiHeader.biHeight=-height;
        bi.bmiHeader.biPlanes=1;
        bi.bmiHeader.biBitCount=32;
        double scale=std::min(double(rect.right)/width,double(rect.bottom)/height);
        int w=int(width*scale),h=int(height*scale);
        StretchDIBits(dc,(rect.right-w)/2,(rect.bottom-h)/2,w,h,0,0,width,height,
                      pixels.data(),&bi,DIB_RGB_COLORS,SRCCOPY);
      }
    }
    EndPaint(window,&ps);
  }
  static LRESULT CALLBACK proc(HWND w,UINT msg,WPARAM a,LPARAM b,UINT_PTR,DWORD_PTR ref) {
    auto* self=reinterpret_cast<VideoWindow*>(ref);
    if (msg==WM_PAINT) { self->paint(); return 0; }
    if (msg==WM_TIMER && self->ended) {
      KillTimer(w,1);
      { std::lock_guard<std::mutex> guard(self->lock); self->pixels.clear(); }
      SetWindowTextW(w,L"TaigaLabs · Akış kapandı. İzin ve kodek desteğini kontrol edin.");
      InvalidateRect(w,nullptr,FALSE);
      return 0;
    }
    if (msg==WM_CLOSE || (msg==WM_KEYDOWN && a==VK_ESCAPE)) {
      DestroyWindow(w); return 0;
    }
    if (msg==WM_NCDESTROY) {
      self->closed=true;
      RemoveWindowSubclass(w,proc,1);
    }
    return DefSubclassProc(w,msg,a,b);
  }
  bool open(HWND owner,const std::string& peer) {
    if (peer.size()!=64) return false;
    const auto receive=entry<ReceiveVideo>("taiga_video_receive");
    window=CreateWindowExW(0,L"STATIC",(L"TaigaLabs · Video · "+std::wstring(peer.begin(),peer.begin()+12)+L" · Esc ile kapat").c_str(),
        WS_OVERLAPPEDWINDOW,CW_USEDEFAULT,CW_USEDEFAULT,960,600,owner,nullptr,GetModuleHandleW(nullptr),nullptr);
    if (!window || !SetWindowSubclass(window,proc,1,reinterpret_cast<DWORD_PTR>(this)) ||
        !SetTimer(window,1,250,nullptr)) return false;
    ShowWindow(window,SW_SHOW);
    decoder=std::make_unique<taiga::Decoder>();
    reader=std::thread([this,peer,receive]{
      active=this;
      receive(peer.data(),consume);
      decoder.reset();
      { std::lock_guard<std::mutex> guard(lock); taiga::Bytes{}.swap(pixels); }
      active=nullptr;
      ended=true;
    });
    return true;
  }
  ~VideoWindow() {
    if (!closed && window) DestroyWindow(window);
    closed=true;
    if (reader.joinable()) reader.join();
  }
};
thread_local VideoWindow* VideoWindow::active=nullptr;
std::unique_ptr<VideoWindow> video_window;
bool watch_video(HWND owner,const std::string& peer) {
  if (video_window && !video_window->closed && !video_window->ended) return false;
  video_window.reset();
  auto next=std::make_unique<VideoWindow>();
  if (!next->open(owner,peer)) return false;
  video_window=std::move(next);
  return true;
}

struct MonitorList {
  std::vector<HMONITOR> items;
  static BOOL CALLBACK collect(HMONITOR monitor,HDC,LPRECT,LPARAM arg) {
    auto& monitors=reinterpret_cast<MonitorList*>(arg)->items;
    if (monitors.size()<32) monitors.push_back(monitor);
    return TRUE;
  }
  HMONITOR choose(HWND owner) {
    items.reserve(32);
    EnumDisplayMonitors(nullptr,nullptr,collect,reinterpret_cast<LPARAM>(this));
    HMENU menu=CreatePopupMenu();
    if (!menu) return nullptr;
    for (size_t i=0;i<items.size();++i) {
      MONITORINFOEXW m{};
      m.cbSize=sizeof(m);
      if (GetMonitorInfoW(items[i],&m)) AppendMenuW(menu,MF_STRING,i+1,m.szDevice);
    }
    POINT p{}; GetCursorPos(&p);
    UINT selected=TrackPopupMenu(menu,TPM_RETURNCMD|TPM_NONOTIFY,p.x,p.y,0,owner,nullptr);
    DestroyMenu(menu);
    return selected && selected<=items.size()?items[selected-1]:nullptr;
  }
};
}
