#pragma once
// TaigaLabs adaptation of PhoneBox ProcessMonitor.cs, (c) 2026 Ersin KOÇ.
// MIT, engine/licenses/PhoneBox-MIT.txt. Local foreground snapshot only.
#include <dxgi1_4.h>
#include <psapi.h>
#include <map>
#include <set>
namespace taiga_health {
using V=flutter::EncodableValue;
using Map=flutter::EncodableMap;
using List=flutter::EncodableList;

struct Groups {
  struct Total {int count{}; int measured{}; int64_t bytes{};};
  std::map<std::string,Total> by_image;
  std::set<DWORD> visited;

  static BOOL CALLBACK collect(HWND window,LPARAM param) noexcept {
    try {
      auto& groups=*reinterpret_cast<Groups*>(param);
      if(groups.visited.size()>=512) return FALSE;
      if(!IsWindowVisible(window) || GetWindow(window,GW_OWNER) ||
          (GetWindowLongPtrW(window,GWL_EXSTYLE)&WS_EX_TOOLWINDOW)) return TRUE;
      DWORD pid{},cloaked=0;
      GetWindowThreadProcessId(window,&pid);
      if(!pid || pid==GetCurrentProcessId() || !groups.visited.insert(pid).second) return TRUE;
      if(SUCCEEDED(DwmGetWindowAttribute(window,DWMWA_CLOAKED,&cloaked,sizeof(cloaked))) && cloaked) return TRUE;
      winrt::handle process{OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,FALSE,pid)};
      if(!process) return TRUE;
      wchar_t path[1024]{};
      DWORD len=1024;
      if(!QueryFullProcessImageNameW(process.get(),0,path,&len)) return TRUE;
      std::wstring name(path,len);
      auto& item=groups.by_image[winrt::to_string(winrt::hstring(name.substr(name.find_last_of(L"\\")+1)))];
      ++item.count;
      PROCESS_MEMORY_COUNTERS mem{};
      mem.cb=sizeof(mem);
      if(GetProcessMemoryInfo(process.get(),&mem,sizeof(mem))) {
        ++item.measured;
        item.bytes+=static_cast<int64_t>(mem.WorkingSetSize);
      }
      return TRUE;
    } catch(...) {return FALSE;}
  }
};
inline V running(){
  Groups groups;
  const bool complete=EnumWindows(Groups::collect,reinterpret_cast<LPARAM>(&groups))!=FALSE;
  List rows;
  for(const auto& entry:groups.by_image) {
    const auto& stats=entry.second;
    Map item{{V("name"),V(entry.first)},{V("count"),V(stats.count)}};
    if(stats.measured==stats.count) item[V("memory")]=V(stats.bytes);
    rows.emplace_back(item);
  }
  return V(Map{{V("rows"),V(rows)},{V("complete"),V(complete)}});
}
inline V adapters(){
  winrt::com_ptr<IDXGIFactory1> factory;
  winrt::check_hresult(CreateDXGIFactory1(__uuidof(IDXGIFactory1),factory.put_void()));
  List rows;
  for(UINT i=0;i<16;++i){
    winrt::com_ptr<IDXGIAdapter1> adapter;
    if(FAILED(factory->EnumAdapters1(i,adapter.put()))) break;
    DXGI_ADAPTER_DESC1 info{};
    if(FAILED(adapter->GetDesc1(&info)) || (info.Flags&DXGI_ADAPTER_FLAG_SOFTWARE)) continue;
    Map row{{V("name"),V(winrt::to_string(winrt::hstring(info.Description)))},
      {V("dedicated"),V(static_cast<int64_t>(info.DedicatedVideoMemory))}};
    auto modern=adapter.try_as<IDXGIAdapter3>();
    DXGI_QUERY_VIDEO_MEMORY_INFO data{};
    if(modern && SUCCEEDED(modern->QueryVideoMemoryInfo(0,DXGI_MEMORY_SEGMENT_GROUP_LOCAL,&data))) {
      row[V("process")]=V(static_cast<int64_t>(data.CurrentUsage));
      row[V("budget")]=V(static_cast<int64_t>(data.Budget));
    }
    rows.emplace_back(row);
  }
  return V(rows);
}
}
