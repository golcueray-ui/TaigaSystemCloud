// Isolated host test. System libx264/libx265 are test fixtures only.
#define TAIGA_CODEC_TEST
#include "../ui/native/windows/taiga_codec.h"
extern "C" int roundtrip(int hevc) {
  try {
    av_log_set_level(AV_LOG_ERROR);
    taiga::Encoder enc;
    taiga::Decoder dec;
    enc.begin(320,240,720,30,hevc!=0,0);
    taiga::Bytes image(320*240*4+64,128);
    int count=0;
    for(int i=0;i<8;++i) {
      image[4]=uint8_t(i*10);
      enc.encode(image.data(),320*4,240,i==0,[&](const auto& packet){
        dec.consume(packet.data(),packet.size(),[&](const auto& pixels){
          taiga::require(dec.w==320 && dec.h==240 && pixels[40]>110 && pixels[40]<145);
          ++count;
        });
      });
    }
    return count;
  } catch(...) {return -1;}
}
