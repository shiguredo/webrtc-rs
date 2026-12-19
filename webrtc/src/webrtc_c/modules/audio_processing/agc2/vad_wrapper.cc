#include "vad_wrapper.h"

#include <cassert>
#include <cstddef>
#include <memory>

// WebRTC
#include <api/audio/audio_view.h>
#include <modules/audio_processing/agc2/cpu_features.h>
#include <modules/audio_processing/agc2/vad_wrapper.h>

#include "../../../common.h"

extern "C" {
WEBRTC_EXPORT struct webrtc_VoiceActivityDetectorWrapper*
webrtc_VoiceActivityDetectorWrapper_new(
    const struct webrtc_AvailableCpuFeatures* cpu_features,
    int sample_rate_hz) {
  assert(cpu_features != nullptr);
  auto features =
      reinterpret_cast<const webrtc::AvailableCpuFeatures*>(cpu_features);
  auto vad = std::make_unique<webrtc::VoiceActivityDetectorWrapper>(
      *features, sample_rate_hz);
  return reinterpret_cast<struct webrtc_VoiceActivityDetectorWrapper*>(
      vad.release());
}

WEBRTC_EXPORT struct webrtc_VoiceActivityDetectorWrapper*
webrtc_VoiceActivityDetectorWrapper_new_with_reset_period(
    int vad_reset_period_ms,
    const struct webrtc_AvailableCpuFeatures* cpu_features,
    int sample_rate_hz) {
  assert(cpu_features != nullptr);
  auto features =
      reinterpret_cast<const webrtc::AvailableCpuFeatures*>(cpu_features);
  auto vad = std::make_unique<webrtc::VoiceActivityDetectorWrapper>(
      vad_reset_period_ms, *features, sample_rate_hz);
  return reinterpret_cast<struct webrtc_VoiceActivityDetectorWrapper*>(
      vad.release());
}

WEBRTC_EXPORT void webrtc_VoiceActivityDetectorWrapper_delete(
    struct webrtc_VoiceActivityDetectorWrapper* self) {
  assert(self != nullptr);
  delete reinterpret_cast<webrtc::VoiceActivityDetectorWrapper*>(self);
}

WEBRTC_EXPORT float webrtc_VoiceActivityDetectorWrapper_Analyze(
    struct webrtc_VoiceActivityDetectorWrapper* self,
    const float* const* channels,
    size_t samples_per_channel,
    size_t num_channels) {
  assert(self != nullptr);
  assert(channels != nullptr);
  auto vad = reinterpret_cast<webrtc::VoiceActivityDetectorWrapper*>(self);
  webrtc::DeinterleavedView<const float> frame(channels, samples_per_channel,
                                               num_channels);
  return vad->Analyze(frame);
}
}
