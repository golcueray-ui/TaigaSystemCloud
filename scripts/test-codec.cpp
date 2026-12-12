// Isolated host test. System libx264/libx265 are test fixtures only.
#define TAIGA_CODEC_TEST
#include "../ui/native/windows/taiga_codec.h"
#include <fstream>
extern "C" int encode_sample(int hevc,const char* path) {
  try {
    av_log_set_level(AV_LOG_ERROR);
    taiga::Encoder enc;
    enc.begin(320,240,720,30,hevc!=0,0);
    taiga::Bytes image(320*240*4+64,128);
    std::ofstream sink(path,std::ios::binary);
    int count=0;
    for(int i=0;i<8;++i) {
      std::fill(image.begin(),image.end(),uint8_t(64+16*i));
      enc.encode(image.data(),320*4,240,i==0,[&](const auto& packet){
        uint32_t n=uint32_t(packet.size());
        for(int k=24;k>=0;k-=8) sink.put(char(n>>k));
        sink.write(reinterpret_cast<const char*>(packet.data()),n);
        ++count;
      });
    }
    return sink.good()?count:-1;
  } catch(...) {return -1;}
}
extern "C" int decode_sample(const char* path) {
  try {
    taiga::Decoder dec;
    std::ifstream src(path,std::ios::binary);
    int count=0;
    while(src.peek()!=EOF) {
      uint32_t len=0;
      for(int i=0;i<4;++i) len=(len<<8)|uint8_t(src.get());
      taiga::require(len>1 && len<=taiga::max_unit);
      taiga::Bytes packet(len);
      src.read(reinterpret_cast<char*>(packet.data()),len);
      taiga::require(src.good());
      dec.consume(packet.data(),packet.size(),[&](const auto& pixels){
        taiga::require(dec.w==320 && dec.h==240 && std::abs(int(pixels[40])-64-16*count)<8);
        ++count;
      });
    }
    return count;
  } catch(...) {return -1;}
}

// Reopen the same viewer for three format changes without recreating its caller.
extern "C" int resize_sample(int hevc) {
  try {
    taiga::Decoder dec;
    int count=0;
    for(const auto width : {320, 480, 320}) {
      taiga::Encoder enc;
      enc.begin(width,240,720,30,hevc!=0,0);
      taiga::Bytes image(width*240*4+64,100);
      for(int i=0;i<3;++i) {
        enc.encode(image.data(),width*4,240,i==0,[&](const auto& packet) {
          dec.consume(packet.data(),packet.size(),[&](const auto& pixels){
            taiga::require(dec.w==width && dec.h==240 && std::abs(int(pixels[40])-100)<8);
            ++count;
          });
        });
      }
    }
    return count;
  } catch(...) {return -1;}
}
