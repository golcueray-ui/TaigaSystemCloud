// Included by the WGC adapter, only when an external shared FFmpeg SDK is selected.
namespace {
using VideoRender = uint8_t (*)(const uint8_t*,size_t);
using ReceiveVideo = uint8_t (*)(const char*,uint8_t,VideoRender);
std::unique_ptr<flutter::MethodChannel<Value>> video_input;
struct VideoWindow {
  HWND edit{},submit{};
  std::string destination,ticket;
  bool gesture=false;
  POINT origin{};
  RECT painted{};
  void send_input(flutter::EncodableMap args) {
    if (closed || ended || !video_input || GetForegroundWindow()!=window) return;
    {
      std::lock_guard<std::mutex> guard(lock);
      if(ticket.empty() || pixels.empty()) return;
      args[Value("ticket")]=Value(ticket);
      ticket.clear();
    }
    args[Value("peer")]=Value(destination);
    video_input->InvokeMethod("input",std::make_unique<Value>(args));
  }
  void controls(bool keyboard) {
    SetWindowTextW(window, L"TaigaLabs · Tıklama izni açık · Esc ile kapat");
    if(!keyboard || edit) return;
    edit=CreateWindowExW(WS_EX_CLIENTEDGE,L"EDIT",L"",WS_CHILD|WS_VISIBLE|ES_AUTOHSCROLL,
      0,0,260,32,window,nullptr,GetModuleHandleW(nullptr),nullptr);
    if(!edit) return;
    SendMessageW(edit,EM_SETLIMITTEXT,100,0);
    submit=CreateWindowExW(0,L"BUTTON",L"Metni gönder",WS_CHILD|WS_VISIBLE|BS_PUSHBUTTON,
      260,0,135,32,window,nullptr,GetModuleHandleW(nullptr),nullptr);
    InvalidateRect(window,nullptr,FALSE);
  }
  HWND window{};
  std::atomic<bool> closed{false}, ended{false};
  std::thread reader;
  std::unique_ptr<Speaker> sound;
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
      if(bytes[0]==4) {
        if(len!=965) return 0;
        if(!self->sound) self->sound=std::make_unique<Speaker>();
        self->sound->write(bytes+5);
        return 1;
      }
      if(bytes[0]==3) {
        if(len!=26) return 0;
        static constexpr char hex[]="0123456789abcdef";
        std::string id;
        for(size_t i=2;i<len;++i) {
          id.push_back(hex[bytes[i]>>4]); id.push_back(hex[bytes[i]&15]);
        }
        std::lock_guard<std::mutex> guard(self->lock);
        self->ticket=std::move(id);
        PostMessageW(self->window,WM_APP+29,bytes[1],0);
        return 1;
      }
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
      if (edit) rect.top=36;
      if (!pixels.empty() && rect.bottom>rect.top && rect.right>0) {
        BITMAPINFO bi{};
        bi.bmiHeader.biSize=sizeof(BITMAPINFOHEADER);
        bi.bmiHeader.biWidth=width;
        bi.bmiHeader.biHeight=-height;
        bi.bmiHeader.biPlanes=1;
        bi.bmiHeader.biBitCount=32;
        double scale=std::min(double(rect.right)/width,double(rect.bottom-rect.top)/height);
        int w=int(width*scale),h=int(height*scale);
        int left=(rect.right-w)/2,top=rect.top+(rect.bottom-rect.top-h)/2;
        painted=RECT{left,top,left+w,top+h};
        StretchDIBits(dc,left,top,w,h,0,0,width,height,
                      pixels.data(),&bi,DIB_RGB_COLORS,SRCCOPY);
      }
    }
    EndPaint(window,&ps);
  }
  static LRESULT CALLBACK proc(HWND w,UINT msg,WPARAM a,LPARAM b,UINT_PTR,DWORD_PTR ref) {
    auto* self=reinterpret_cast<VideoWindow*>(ref);
    if (msg==WM_APP+29 && !self->ended) {self->controls(a==1);return 0;}
    if (msg==WM_COMMAND && self->submit && reinterpret_cast<HWND>(b)==self->submit &&
        HIWORD(a)==BN_CLICKED) {
      wchar_t value[101]{};
      GetWindowTextW(self->edit,value,101);
      std::string text=winrt::to_string(winrt::hstring(value));
      if(!text.empty() && text.size()<=256) {
        self->send_input({{Value("kind"),Value("text")},{Value("text"),Value(text)}});
        SetWindowTextW(self->edit,L"");
      }
      return 0;
    }
    if (msg==WM_LBUTTONDOWN || msg==WM_LBUTTONUP) {
      POINT pt{short(LOWORD(b)),short(HIWORD(b))};
      const RECT& box=self->painted;
      if(!PtInRect(&box,pt)) {self->gesture=false;return 0;}
      POINT p{MulDiv(pt.x-box.left,10000,box.right-box.left),
              MulDiv(pt.y-box.top,10000,box.bottom-box.top)};
      if(msg==WM_LBUTTONDOWN) {self->origin=p;self->gesture=true;}
      else if(self->gesture) {
        self->gesture=false;
        flutter::EncodableList points;
        for(auto n:{self->origin.x,self->origin.y,p.x,p.y}) {
          if(n<300 || n>9700) return 0;
          points.emplace_back(int32_t(n));
        }
        self->send_input({{Value("kind"),Value("gesture")},{Value("points"),Value(points)}});
      }
      return 0;
    }
    if (msg==WM_KILLFOCUS || msg==WM_SIZE) self->gesture=false;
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
  bool open(HWND owner,const std::string& peer,bool listen) {
    if (peer.size()!=64) return false;
    destination=peer;
    const auto receive=entry<ReceiveVideo>("taiga_av_receive");
    window=CreateWindowExW(0,L"STATIC",(L"TaigaLabs · Video · "+std::wstring(peer.begin(),peer.begin()+12)+L" · Esc ile kapat").c_str(),
        WS_OVERLAPPEDWINDOW|WS_CLIPCHILDREN|SS_NOTIFY,CW_USEDEFAULT,CW_USEDEFAULT,960,600,owner,nullptr,GetModuleHandleW(nullptr),nullptr);
    if (!window || !SetWindowSubclass(window,proc,1,reinterpret_cast<DWORD_PTR>(this)) ||
        !SetTimer(window,1,250,nullptr)) return false;
    ShowWindow(window,SW_SHOW);
    decoder=std::make_unique<taiga::Decoder>();
    reader=std::thread([this,peer,receive,listen]{
      active=this;
      receive(peer.data(),listen?1:0,consume);
      sound.reset();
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
bool watch_video(HWND owner,const std::string& peer,bool listen) {
  if (video_window && !video_window->closed && !video_window->ended) return false;
  video_window.reset();
  auto next=std::make_unique<VideoWindow>();
  if (!next->open(owner,peer,listen)) return false;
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
