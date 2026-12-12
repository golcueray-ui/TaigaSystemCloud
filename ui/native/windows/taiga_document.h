#pragma once
// Windows.Data.Pdf consumes an authenticated, seekable Iroh reader. No local
// listener, file path delegation, temporary document or external PDF viewer.
#include <winrt/Windows.Data.Pdf.h>
#include <winrt/Windows.Storage.Streams.h>
#include <atomic>
#include <mutex>
#include <cmath>
#include <chrono>

namespace taiga_document {
using namespace winrt::Windows::Storage::Streams;
using namespace winrt::Windows::Foundation;
using V=flutter::EncodableValue;
using Read=int32_t(*)(const char*,uint64_t,uint8_t*,uint32_t);
struct Source {
  std::string request;
  uint64_t length;
  Read read;
  bool playback=false;
  std::atomic<bool> stopped{false};
  std::atomic<int> reads{0};
  std::mutex transfer;
  std::atomic<int64_t> bytes{0};
  std::chrono::steady_clock::time_point deadline=std::chrono::steady_clock::now()+std::chrono::seconds(60);
  void check() const {
    if(stopped.load() || (!playback && std::chrono::steady_clock::now()>deadline))
      throw winrt::hresult_canceled();
  }
};
inline std::shared_ptr<Source> active; // accessed only on the Flutter STA
struct Stream final : winrt::implements<Stream,IRandomAccessStream,IInputStream,IOutputStream,IClosable> {
  std::shared_ptr<Source> source;
  std::atomic<bool> closed{false};
  std::mutex cursor;
  uint64_t pos;
  Stream(std::shared_ptr<Source> shared,uint64_t offset):source(std::move(shared)),pos(offset){}
  void Close(){closed=true;}
  bool CanRead() const {return !closed;}
  bool CanWrite() const {return false;}
  uint64_t Size() const {return source->length;}
  void Size(uint64_t){throw winrt::hresult_access_denied();}
  uint64_t Position(){std::lock_guard guard(cursor);return pos;}
  void Seek(uint64_t offset){
    if(closed || offset>Size()) throw winrt::hresult_invalid_argument();
    std::lock_guard guard(cursor); pos=offset;
  }
  IInputStream GetInputStreamAt(uint64_t offset){
    if(closed || offset>Size()) throw winrt::hresult_invalid_argument();
    return winrt::make_self<Stream>(source,offset).as<IInputStream>();
  }
  IRandomAccessStream CloneStream(){
    if(closed) throw winrt::hresult_canceled();
    return winrt::make_self<Stream>(source,Position()).as<IRandomAccessStream>();
  }
  IOutputStream GetOutputStreamAt(uint64_t){throw winrt::hresult_access_denied();}
  IAsyncOperationWithProgress<uint32_t,uint32_t> WriteAsync(IBuffer const&){throw winrt::hresult_access_denied();}
  IAsyncOperation<bool> FlushAsync(){throw winrt::hresult_access_denied();}
  IAsyncOperationWithProgress<IBuffer,uint32_t> ReadAsync(IBuffer buffer,uint32_t count,InputStreamOptions mode){
    [[maybe_unused]] auto lifetime=get_strong();
    co_await winrt::resume_background();
    auto cancel=co_await winrt::get_cancellation_token();
    if(count>buffer.Capacity()) throw winrt::hresult_invalid_argument();
    std::unique_lock guard(cursor);
    buffer.Length(0);
    uint32_t done=0;
    while(done<count && pos<Size()){
      source->check();
      if(closed || cancel()) throw winrt::hresult_canceled();
      const auto n=static_cast<uint32_t>(std::min<uint64_t>({count-done,262144,Size()-pos}));
      if(!source->playback && (++source->reads>4096 || (source->bytes+=n)>96*1024*1024))
        throw winrt::hresult_error(E_OUTOFMEMORY);
      {
        // Clones can seek independently but share a single in-flight range.
        std::lock_guard queue(source->transfer);
        source->check();
        if(closed || cancel()) throw winrt::hresult_canceled();
        if(source->read(source->request.c_str(),pos,buffer.data()+done,n)!=static_cast<int32_t>(n))
          throw winrt::hresult_error(E_FAIL);
      }
      source->check();
      pos+=n;done+=n;
      if(mode==InputStreamOptions::Partial) break;
    }
    buffer.Length(done);
    guard.unlock();
    co_return buffer;
  }
};
inline winrt::fire_and_forget page(std::shared_ptr<Source> input,uint32_t index,
                                   std::unique_ptr<flutter::MethodResult<V>> result){
  using namespace winrt::Windows::Data::Pdf;
  winrt::apartment_context ui;
  flutter::EncodableMap reply;
  try {
    co_await winrt::resume_background();
    auto stream=winrt::make_self<Stream>(input,0).as<IRandomAccessStream>();
    auto pdf=co_await PdfDocument::LoadFromStreamAsync(stream);
    input->check();
    if(index>=pdf.PageCount()) throw winrt::hresult_invalid_argument();
    auto sheet=pdf.GetPage(index);
    auto size=sheet.Size();
    if(!std::isfinite(size.Width) || !std::isfinite(size.Height) ||
       size.Width<=0 || size.Height<=0) throw winrt::hresult_invalid_argument();
    PdfPageRenderOptions options;
    double scale=1800.0/std::max(size.Width,size.Height);
    options.DestinationWidth(std::max(1u,static_cast<uint32_t>(scale*size.Width)));
    options.DestinationHeight(std::max(1u,static_cast<uint32_t>(scale*size.Height)));
    InMemoryRandomAccessStream image;
    co_await sheet.RenderToStreamAsync(image,options);
    sheet.Close();
    input->check();
    if(!image.Size() || image.Size()>16*1024*1024) throw winrt::hresult_error(E_FAIL);
    DataReader reader(image.GetInputStreamAt(0));
    auto length=static_cast<uint32_t>(image.Size());
    auto loaded=co_await reader.LoadAsync(length);
    if(loaded!=length) throw winrt::hresult_error(E_FAIL);
    std::vector<uint8_t> png(length);
    reader.ReadBytes(png);
    reply[V("pages")]=V(static_cast<int64_t>(pdf.PageCount()));
    reply[V("image")]=V(std::move(png));
  } catch(...) {reply.clear();}
  co_await ui;
  if(active==input) active.reset();
  if(input->stopped || reply.empty()) result->Error("pdf","PDF okunamadı. Parola, belge boyutu, bağlantı ve erişim iznini kontrol edin.");
  else result->Success(V(std::move(reply)));
}
}
