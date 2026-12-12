#pragma once
// TaigaLabs C++ adaptation of Tether's d3d11/encoder.rs and encoder_common.rs
// (c) 2026 Nick Chapman, MIT, see engine/licenses/Tether-MIT.txt.
// Accepts WGC BGRA frames and emits Android-compatible Annex B access units.
#include <algorithm>
#include <cstdint>
#include <cstring>
#include <functional>
#include <stdexcept>
#include <string>
#include <vector>
extern "C" {
#include <libavcodec/avcodec.h>
#include <libavutil/opt.h>
#include <libavutil/hwcontext.h>
#include <libavutil/pixdesc.h>
#include <libswscale/swscale.h>
}
namespace taiga {
using Bytes = std::vector<uint8_t>;
using Emit = std::function<void(const Bytes&)>;
constexpr size_t max_unit = 2*1024*1024;
inline void require(bool ok) {
  if (!ok) throw std::runtime_error("Video format or codec unavailable");
}

struct Codec {
  AVCodecContext* ctx = nullptr;
  AVPacket* packet = av_packet_alloc();
  AVFrame* frame = av_frame_alloc();
  SwsContext* scale = nullptr;
  int w = 0, h = 0;
  Codec() = default;
  Codec(const Codec&) = delete;
  Codec& operator=(const Codec&) = delete;
  ~Codec() {
    av_frame_free(&frame);
    av_packet_free(&packet);
    avcodec_free_context(&ctx);
    sws_freeContext(scale);
  }
};

inline size_t prefix(const Bytes& data, size_t i) {
  if (i+3 > data.size() || data[i] || data[i+1]) return 0;
  if (data[i+2] == 1) return 3;
  return i+4 <= data.size() && !data[i+2] && data[i+3] == 1 ? 4 : 0;
}

// Split Annex B NALUs. AVC requires separate csd-0/1, HEVC one VPS/SPS/PPS.
inline Bytes config(const Bytes& key, bool hevc, int w, int h) {
  Bytes sets[3];
  for (size_t i=0; i<key.size();) {
    size_t sc=prefix(key,i);
    if (!sc) { ++i; continue; }
    size_t begin=i+sc;
    i=begin;
    while (i<key.size() && !prefix(key,i)) ++i;
    if (begin==i) continue;
    int kind=hevc ? ((key[begin]>>1)&63)-32 : (key[begin]&31)-7;
    if (kind<0 || kind>(hevc?2:1)) continue;
    require(i-begin<65520);
    auto& b=sets[kind];
    b={0,0,0,1};
    b.insert(b.end(),key.data()+begin,key.data()+i);
  }
  require(!sets[0].empty() && !sets[1].empty() && (!hevc || !sets[2].empty()));
  size_t total = sets[0].size()+sets[1].size()+sets[2].size();
  require(total<=65526);
  size_t n=hevc?total:sets[0].size();
  Bytes out={0,uint8_t(hevc?2:1),uint8_t(w>>8),uint8_t(w),uint8_t(h>>8),uint8_t(h),
             0,0,uint8_t(n>>8),uint8_t(n)};
  for (auto& b: sets) out.insert(out.end(),b.begin(),b.end());
  return out;
}

struct Encoder : Codec {
  bool hevc=false, ready=false;
  int64_t pts=0;
  Bytes extra;
  std::string backend;

  bool open(const std::string& name, int fps, int rate) {
    const AVCodec* codec=avcodec_find_encoder_by_name(name.c_str());
    if (!codec) return false;
    avcodec_free_context(&ctx);
    ctx=avcodec_alloc_context3(codec);
    require(ctx!=nullptr);
    ctx->width=w; ctx->height=h;
    ctx->time_base={1,fps}; ctx->framerate={fps,1};
    ctx->bit_rate=rate; ctx->gop_size=fps; ctx->max_b_frames=0;
    ctx->thread_count=2;
    ctx->flags |= AV_CODEC_FLAG_LOW_DELAY;
    const bool mf=name.find("_mf")!=std::string::npos;
    if (!mf) ctx->flags |= AV_CODEC_FLAG_GLOBAL_HEADER;
    ctx->pix_fmt=AV_PIX_FMT_NV12;
    AVDictionary* opts=nullptr;
    auto option=[&](const char* k,const char* v){ av_dict_set(&opts,k,v,0); };
    if (name.find("nvenc")!=std::string::npos) {
      option("delay","0"); option("zerolatency","1"); option("tune","ull"); option("forced-idr","1");
    } else if (name.find("qsv")!=std::string::npos) {
      option("async_depth","1"); option("forced_idr","1");
    } else if (name.find("amf")!=std::string::npos) {
      option("usage","ultralowlatency"); option("quality","speed"); option("async_depth","1");
    } else if (mf) {
      option("scenario","display_remoting");
    } else {
      ctx->pix_fmt=AV_PIX_FMT_YUV420P;
#ifdef TAIGA_CODEC_TEST
      option("preset","ultrafast"); option("tune","zerolatency");
      if (hevc) option("x265-params","pools=none:frame-threads=1:log-level=error");
#endif
    }
    int rc=avcodec_open2(ctx,codec,&opts);
    av_dict_free(&opts);
    if (rc<0) return false;
    if (ctx->extradata_size>0) {
      if (ctx->extradata_size>65526) return false;
      extra.assign(ctx->extradata,ctx->extradata+ctx->extradata_size);
      if (!prefix(extra,0)) { extra.clear(); return false; }
    }
    backend=name;
    return true;
  }
  void begin(int width, int height, int limit, int fps, bool use_hevc, unsigned vendor, int percent=100) {
    require(!ctx && frame && packet && width>=16 && height>=16 && width<=8192 && height<=8192);
    require((fps==30 || fps==60) && (limit==720 || limit==1080 || limit==1440));
    hevc=use_hevc;
    double factor=std::min({1.,double(limit)/std::min(width,height),
                            (limit*16./9)/std::max(width,height)});
    w=int(width*factor)&~15; h=int(height*factor)&~15;
    require(w>=16 && h>=16);
    int rate=std::clamp(w*h*fps/9,1500000,18000000)/100*std::clamp(percent,25,100);
    std::string base=hevc?"hevc_":"h264_";
    std::vector<std::string> candidates;
    if (vendor==0x10de) candidates.push_back(base+"nvenc");
    if (vendor==0x8086) candidates.push_back(base+"qsv");
    if (vendor==0x1002) candidates.push_back(base+"amf");
    candidates.push_back(base+"mf");
    if (!hevc) candidates.push_back("libopenh264");
#ifdef TAIGA_CODEC_TEST
    candidates={hevc?"libx265":"libx264"};
#endif
    for (const auto& c:candidates) if (open(c,fps,rate)) break;
    require(!backend.empty());
    frame->width=w; frame->height=h; frame->format=ctx->pix_fmt;
    require(av_frame_get_buffer(frame,32)>=0);
    scale=sws_getContext(width,height,AV_PIX_FMT_BGRA,w,h,ctx->pix_fmt,SWS_FAST_BILINEAR,nullptr,nullptr,nullptr);
    require(scale!=nullptr);
  }
  void encode(const uint8_t* bgra,int stride,int height,bool force,const Emit& emit) {
    require(av_frame_make_writable(frame)>=0);
    const uint8_t* pixels[4]={bgra};
    const int pitches[4]={stride};
    require(sws_scale(scale,pixels,pitches,0,height,frame->data,frame->linesize)==h);
    frame->pts=pts++;
    frame->pict_type=force?AV_PICTURE_TYPE_I:AV_PICTURE_TYPE_NONE;
    require(avcodec_send_frame(ctx,frame)>=0);
    for (;;) {
      int rc=avcodec_receive_packet(ctx,packet);
      if (rc==AVERROR(EAGAIN) || rc==AVERROR_EOF) break;
      require(rc>=0 && packet->size>0 && size_t(packet->size)+extra.size()<max_unit);
      bool key=(packet->flags&AV_PKT_FLAG_KEY)!=0;
      Bytes data{uint8_t(key?1:2)};
      if (key) data.insert(data.end(),extra.begin(),extra.end());
      data.insert(data.end(),packet->data,packet->data+packet->size);
      av_packet_unref(packet);
      if (key && !ready) { emit(config(data,hevc,w,h)); ready=true; }
      if (ready) emit(data);
    }
  }
};

// Tether d3d11/decoder.rs accelerated selection and CPU readback adapted for
// FFmpeg 7.1. Select a software pixel format when D3D11VA is unavailable.
struct Decoder : Codec {
  AVFrame* cpu=av_frame_alloc();
  ~Decoder(){av_frame_free(&cpu);}
  static AVPixelFormat choose(AVCodecContext* context,const AVPixelFormat* formats) {
    AVPixelFormat fallback=AV_PIX_FMT_NONE;
    for(auto p=formats;*p!=AV_PIX_FMT_NONE;++p) {
      if(context->hw_device_ctx && *p==AV_PIX_FMT_D3D11) return *p;
      auto desc=av_pix_fmt_desc_get(*p);
      if(fallback==AV_PIX_FMT_NONE && desc && !(desc->flags&AV_PIX_FMT_FLAG_HWACCEL)) fallback=*p;
    }
    return fallback;
  }
  static void prefer_gpu(AVCodecContext* context,const AVCodec* codec) {
    context->get_format=choose;
    for(int i=0;;++i){
      const auto* option=avcodec_get_hw_config(codec,i);
      if(!option) return;
      if(option->device_type==AV_HWDEVICE_TYPE_D3D11VA &&
          option->pix_fmt==AV_PIX_FMT_D3D11 && (option->methods&AV_CODEC_HW_CONFIG_METHOD_HW_DEVICE_CTX)){
        av_hwdevice_ctx_create(&context->hw_device_ctx,option->device_type,nullptr,nullptr,0);
        return;
      }
    }
  }
  Bytes header;
  bool first=true;
  void consume(const uint8_t* data,size_t len,const Emit& render) {
    require(len>=2 && len<=max_unit);
    if (data[0]==0 && ctx){
      avcodec_free_context(&ctx);
      av_frame_unref(frame);
      first=true;
    }
    if (!ctx) {
      require(cpu && frame && packet && !data[0] && len>=12 && len<=65536 && (data[1]==1 || data[1]==2));
      w=data[2]*256+data[3]; h=data[4]*256+data[5];
      require(std::min(w,h)>=16 && std::min(w,h)<=1440 && std::max(w,h)<=2560);
      header.assign(data+10,data+len);
      require(prefix(header,0)!=0);
      auto codec=avcodec_find_decoder(data[1]==1?AV_CODEC_ID_H264:AV_CODEC_ID_HEVC);
      require(codec!=nullptr);
      ctx=avcodec_alloc_context3(codec);
      require(ctx!=nullptr);
      ctx->max_pixels=2560*1472; ctx->thread_count=2; ctx->thread_type=FF_THREAD_SLICE;
      ctx->flags|=AV_CODEC_FLAG_LOW_DELAY;
      prefer_gpu(ctx,codec);
      require(avcodec_open2(ctx,codec,nullptr)>=0);
      return;
    }
    require((data[0]==1 || (!first && data[0]==2)) && len+header.size()<=max_unit+65536);
    const size_t skip=first?header.size():0;
    require(av_new_packet(packet,int(len-1+skip))>=0);
    if (skip) std::memcpy(packet->data,header.data(),skip);
    std::memcpy(packet->data+skip,data+1,len-1);
    first=false;
    int rc=avcodec_send_packet(ctx,packet);
    av_packet_unref(packet);
    require(rc>=0);
    while ((rc=avcodec_receive_frame(ctx,frame))>=0) {
      require(frame->width==w && frame->height==h);
      AVFrame* image=frame;
      if (frame->format==AV_PIX_FMT_D3D11) {
        av_frame_unref(cpu);
        require(av_hwframe_transfer_data(cpu,frame,0)>=0);
        require(cpu->format==AV_PIX_FMT_NV12 || cpu->format==AV_PIX_FMT_P010LE);
        image=cpu;
      }
      scale=sws_getCachedContext(scale,w,h,AVPixelFormat(image->format),w,h,AV_PIX_FMT_BGRA,
                                 SWS_FAST_BILINEAR,nullptr,nullptr,nullptr);
      require(scale!=nullptr);
      Bytes out(size_t(w)*h*4+AV_INPUT_BUFFER_PADDING_SIZE);
      uint8_t* planes[4]={out.data()}; int strides[4]={w*4};
      require(sws_scale(scale,image->data,image->linesize,0,h,planes,strides)==h);
      av_frame_unref(frame);
      render(out);
    }
    require(rc==AVERROR(EAGAIN) || rc==AVERROR_EOF);
  }
};
}
