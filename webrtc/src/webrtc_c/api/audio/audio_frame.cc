#include "audio_frame.h"

#include <assert.h>
#include <stddef.h>
#include <stdint.h>

// WebRTC
#include <api/audio/audio_frame.h>
#include <api/audio/audio_view.h>

#include "../../common.h"

// -------------------------
// webrtc::AudioFrame
// -------------------------

extern "C" {
WEBRTC_EXPORT struct webrtc_AudioFrame* webrtc_AudioFrame_new() {
  auto frame = new webrtc::AudioFrame();
  return reinterpret_cast<struct webrtc_AudioFrame*>(frame);
}
WEBRTC_EXPORT struct webrtc_AudioFrame* webrtc_AudioFrame_new_with_config(
    int sample_rate_hz,
    size_t num_channels) {
  auto frame = new webrtc::AudioFrame(sample_rate_hz, num_channels);
  return reinterpret_cast<struct webrtc_AudioFrame*>(frame);
}
WEBRTC_EXPORT void webrtc_AudioFrame_delete(struct webrtc_AudioFrame* self) {
  auto frame = reinterpret_cast<webrtc::AudioFrame*>(self);
  delete frame;
}
WEBRTC_EXPORT size_t
webrtc_AudioFrame_max_16bit_samples(const struct webrtc_AudioFrame* self) {
  assert(self != nullptr);
  auto frame = reinterpret_cast<const webrtc::AudioFrame*>(self);
  return frame->max_16bit_samples();
}
WEBRTC_EXPORT size_t
webrtc_AudioFrame_samples_per_channel(const struct webrtc_AudioFrame* self) {
  assert(self != nullptr);
  auto frame = reinterpret_cast<const webrtc::AudioFrame*>(self);
  return frame->samples_per_channel();
}
WEBRTC_EXPORT int webrtc_AudioFrame_sample_rate_hz(
    const struct webrtc_AudioFrame* self) {
  assert(self != nullptr);
  auto frame = reinterpret_cast<const webrtc::AudioFrame*>(self);
  return frame->sample_rate_hz();
}
WEBRTC_EXPORT size_t
webrtc_AudioFrame_num_channels(const struct webrtc_AudioFrame* self) {
  assert(self != nullptr);
  auto frame = reinterpret_cast<const webrtc::AudioFrame*>(self);
  return frame->num_channels();
}
WEBRTC_EXPORT const int16_t* webrtc_AudioFrame_data(
    const struct webrtc_AudioFrame* self) {
  assert(self != nullptr);
  auto frame = reinterpret_cast<const webrtc::AudioFrame*>(self);
  return frame->data();
}
WEBRTC_EXPORT void webrtc_AudioFrame_data_view(
    const struct webrtc_AudioFrame* self,
    const int16_t** out_data,
    size_t* out_size) {
  assert(self != nullptr);
  auto frame = reinterpret_cast<const webrtc::AudioFrame*>(self);
  auto view = frame->data_view();
  *out_data = view.data().data();
  *out_size = view.data().size();
}
WEBRTC_EXPORT int16_t* webrtc_AudioFrame_mutable_data(
    struct webrtc_AudioFrame* self) {
  assert(self != nullptr);
  auto frame = reinterpret_cast<webrtc::AudioFrame*>(self);
  return frame->mutable_data();
}
WEBRTC_EXPORT void webrtc_AudioFrame_mutable_data_with_size(
    struct webrtc_AudioFrame* self,
    size_t samples_per_channel,
    size_t num_channels,
    int16_t** out_data,
    size_t* out_size) {
  assert(self != nullptr);
  auto frame = reinterpret_cast<webrtc::AudioFrame*>(self);
  auto view = frame->mutable_data(samples_per_channel, num_channels);
  *out_data = view.data().data();
  *out_size = view.data().size();
}
WEBRTC_EXPORT void webrtc_AudioFrame_Mute(struct webrtc_AudioFrame* self) {
  assert(self != nullptr);
  auto frame = reinterpret_cast<webrtc::AudioFrame*>(self);
  frame->Mute();
}
WEBRTC_EXPORT int webrtc_AudioFrame_muted(
    const struct webrtc_AudioFrame* self) {
  assert(self != nullptr);
  auto frame = reinterpret_cast<const webrtc::AudioFrame*>(self);
  return frame->muted() ? 1 : 0;
}
WEBRTC_EXPORT void webrtc_AudioFrame_CopyFrom(
    struct webrtc_AudioFrame* self,
    const struct webrtc_AudioFrame* src) {
  assert(self != nullptr);
  assert(src != nullptr);
  auto frame = reinterpret_cast<webrtc::AudioFrame*>(self);
  auto source = reinterpret_cast<const webrtc::AudioFrame*>(src);
  frame->CopyFrom(*source);
}
WEBRTC_EXPORT uint32_t
webrtc_AudioFrame_get_timestamp(const struct webrtc_AudioFrame* self) {
  assert(self != nullptr);
  auto frame = reinterpret_cast<const webrtc::AudioFrame*>(self);
  return frame->timestamp_;
}
WEBRTC_EXPORT void webrtc_AudioFrame_set_timestamp(
    struct webrtc_AudioFrame* self,
    uint32_t value) {
  assert(self != nullptr);
  auto frame = reinterpret_cast<webrtc::AudioFrame*>(self);
  frame->timestamp_ = value;
}
WEBRTC_EXPORT int64_t
webrtc_AudioFrame_get_elapsed_time_ms(const struct webrtc_AudioFrame* self) {
  assert(self != nullptr);
  auto frame = reinterpret_cast<const webrtc::AudioFrame*>(self);
  return frame->elapsed_time_ms_;
}
WEBRTC_EXPORT void webrtc_AudioFrame_set_elapsed_time_ms(
    struct webrtc_AudioFrame* self,
    int64_t value) {
  assert(self != nullptr);
  auto frame = reinterpret_cast<webrtc::AudioFrame*>(self);
  frame->elapsed_time_ms_ = value;
}
WEBRTC_EXPORT int64_t
webrtc_AudioFrame_get_ntp_time_ms(const struct webrtc_AudioFrame* self) {
  assert(self != nullptr);
  auto frame = reinterpret_cast<const webrtc::AudioFrame*>(self);
  return frame->ntp_time_ms_;
}
WEBRTC_EXPORT void webrtc_AudioFrame_set_ntp_time_ms(
    struct webrtc_AudioFrame* self,
    int64_t value) {
  assert(self != nullptr);
  auto frame = reinterpret_cast<webrtc::AudioFrame*>(self);
  frame->ntp_time_ms_ = value;
}
}
