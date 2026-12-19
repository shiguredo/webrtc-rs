#include "push_resampler.h"

#include <assert.h>
#include <stddef.h>
#include <stdint.h>

// WebRTC
#include <api/audio/audio_view.h>
#include <common_audio/resampler/include/push_resampler.h>

#include "../../../common.h"

// -------------------------
// webrtc::PushResampler<int16_t>
// -------------------------

extern "C" {
WEBRTC_EXPORT struct webrtc_PushResamplerInt16*
webrtc_PushResamplerInt16_new() {
  auto resampler = new webrtc::PushResampler<int16_t>();
  return reinterpret_cast<struct webrtc_PushResamplerInt16*>(resampler);
}
WEBRTC_EXPORT struct webrtc_PushResamplerInt16*
webrtc_PushResamplerInt16_new_with_config(size_t src_samples_per_channel,
                                          size_t dst_samples_per_channel,
                                          size_t num_channels) {
  auto resampler = new webrtc::PushResampler<int16_t>(
      src_samples_per_channel, dst_samples_per_channel, num_channels);
  return reinterpret_cast<struct webrtc_PushResamplerInt16*>(resampler);
}
WEBRTC_EXPORT void webrtc_PushResamplerInt16_delete(
    struct webrtc_PushResamplerInt16* self) {
  auto resampler = reinterpret_cast<webrtc::PushResampler<int16_t>*>(self);
  delete resampler;
}
WEBRTC_EXPORT void webrtc_PushResamplerInt16_Resample(
    struct webrtc_PushResamplerInt16* self,
    const int16_t* src_data,
    size_t src_samples_per_channel,
    size_t src_num_channels,
    int16_t* dst_data,
    size_t dst_samples_per_channel,
    size_t dst_num_channels) {
  assert(self != nullptr);
  assert(src_data != nullptr);
  assert(dst_data != nullptr);
  auto resampler = reinterpret_cast<webrtc::PushResampler<int16_t>*>(self);
  webrtc::InterleavedView<const int16_t> src_view(
      src_data, src_samples_per_channel, src_num_channels);
  webrtc::InterleavedView<int16_t> dst_view(dst_data, dst_samples_per_channel,
                                            dst_num_channels);
  resampler->Resample(src_view, dst_view);
}
}
