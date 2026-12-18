#include "remix_resample.h"

#include <assert.h>
#include <stddef.h>
#include <stdint.h>

// WebRTC
#include <api/audio/audio_frame.h>
#include <api/audio/audio_view.h>
#include <audio/remix_resample.h>
#include <common_audio/resampler/include/push_resampler.h>

#include "../common.h"

// -------------------------
// webrtc::voe::RemixAndResample
// -------------------------

extern "C" {
WEBRTC_EXPORT void webrtc_voe_RemixAndResample(
    const struct webrtc_AudioFrame* src_frame,
    struct webrtc_PushResamplerInt16* resampler,
    struct webrtc_AudioFrame* dst_frame) {
  assert(src_frame != nullptr);
  assert(resampler != nullptr);
  assert(dst_frame != nullptr);
  auto src = reinterpret_cast<const webrtc::AudioFrame*>(src_frame);
  auto r = reinterpret_cast<webrtc::PushResampler<int16_t>*>(resampler);
  auto dst = reinterpret_cast<webrtc::AudioFrame*>(dst_frame);
  webrtc::voe::RemixAndResample(*src, r, dst);
}
WEBRTC_EXPORT void webrtc_voe_RemixAndResampleWithInterleavedView(
    const int16_t* src_data,
    size_t src_samples_per_channel,
    size_t src_num_channels,
    int sample_rate_hz,
    struct webrtc_PushResamplerInt16* resampler,
    struct webrtc_AudioFrame* dst_frame) {
  assert(src_data != nullptr);
  assert(resampler != nullptr);
  assert(dst_frame != nullptr);
  auto r = reinterpret_cast<webrtc::PushResampler<int16_t>*>(resampler);
  auto dst = reinterpret_cast<webrtc::AudioFrame*>(dst_frame);
  webrtc::InterleavedView<const int16_t> src_view(
      src_data, src_samples_per_channel, src_num_channels);
  webrtc::voe::RemixAndResample(src_view, sample_rate_hz, r, dst);
}
}
