#pragma once

#include <stddef.h>
#include <stdint.h>

#include "../common.h"
#include "../std.h"
#include "rtp_packet_infos.h"
#include "video/video_sink_interface.h"
#include "video/video_source_interface.h"

#if defined(__cplusplus)
extern "C" {
#endif

// -------------------------
// webrtc::VideoTrackSourceInterface
// -------------------------

WEBRTC_DECLARE_REFCOUNTED(webrtc_VideoTrackSourceInterface);

// -------------------------
// webrtc::MediaStreamTrackInterface
// -------------------------

WEBRTC_DECLARE_REFCOUNTED(webrtc_MediaStreamTrackInterface);
WEBRTC_DECLARE_CAST_REFCOUNTED(webrtc_MediaStreamTrackInterface,
                               webrtc_VideoTrackInterface);
WEBRTC_DECLARE_CAST_REFCOUNTED(webrtc_MediaStreamTrackInterface,
                               webrtc_AudioTrackInterface);
WEBRTC_EXPORT struct std_string_unique* webrtc_MediaStreamTrackInterface_kind(
    const struct webrtc_MediaStreamTrackInterface* self);
WEBRTC_EXPORT struct std_string_unique* webrtc_MediaStreamTrackInterface_id(
    const struct webrtc_MediaStreamTrackInterface* self);
WEBRTC_EXPORT int8_t webrtc_MediaStreamTrackInterface_enabled(
    const struct webrtc_MediaStreamTrackInterface* self);
WEBRTC_EXPORT int8_t webrtc_MediaStreamTrackInterface_set_enabled(
    struct webrtc_MediaStreamTrackInterface* self,
    int8_t enable);

// TrackState 定数
typedef int webrtc_MediaStreamTrackInterface_TrackState;
WEBRTC_EXPORT extern const int
    webrtc_MediaStreamTrackInterface_TrackState_kLive;
WEBRTC_EXPORT extern const int
    webrtc_MediaStreamTrackInterface_TrackState_kEnded;
WEBRTC_EXPORT webrtc_MediaStreamTrackInterface_TrackState
webrtc_MediaStreamTrackInterface_state(
    const struct webrtc_MediaStreamTrackInterface* self);

// -------------------------
// webrtc::VideoTrackInterface
// -------------------------

WEBRTC_DECLARE_REFCOUNTED(webrtc_VideoTrackInterface);
WEBRTC_DECLARE_CAST_REFCOUNTED(webrtc_VideoTrackInterface,
                               webrtc_MediaStreamTrackInterface);
WEBRTC_EXPORT void webrtc_VideoTrackInterface_AddOrUpdateSink(
    struct webrtc_VideoTrackInterface* self,
    struct webrtc_VideoSinkInterface* sink,
    const struct webrtc_VideoSinkWants* wants);
WEBRTC_EXPORT void webrtc_VideoTrackInterface_RemoveSink(
    struct webrtc_VideoTrackInterface* self,
    struct webrtc_VideoSinkInterface* sink);

// -------------------------
// webrtc::MediaSourceInterface
// -------------------------

// MediaSourceInterface::SourceState 定数
typedef int webrtc_MediaSourceInterface_SourceState;
WEBRTC_EXPORT extern const int
    webrtc_MediaSourceInterface_SourceState_kInitializing;
WEBRTC_EXPORT extern const int webrtc_MediaSourceInterface_SourceState_kLive;
WEBRTC_EXPORT extern const int webrtc_MediaSourceInterface_SourceState_kEnded;
WEBRTC_EXPORT extern const int webrtc_MediaSourceInterface_SourceState_kMuted;

// -------------------------
// webrtc::AudioSourceInterface
// -------------------------

struct webrtc_AudioTrackSinkInterface;

WEBRTC_DECLARE_REFCOUNTED(webrtc_AudioSourceInterface);

// 全コールバックは必須（null 非許容）。
// 呼び出し側は全関数ポインタを非 null で設定しなければならない。
struct webrtc_AudioSourceInterface_cbs {
  webrtc_MediaSourceInterface_SourceState (*State)(void* user_data);
  int (*Remote)(void* user_data);
  void (*AddSink)(struct webrtc_AudioTrackSinkInterface* sink, void* user_data);
  void (*RemoveSink)(struct webrtc_AudioTrackSinkInterface* sink,
                     void* user_data);
  void (*OnDestroy)(void* user_data);
};

WEBRTC_EXPORT struct webrtc_AudioSourceInterface_refcounted*
webrtc_AudioSourceInterface_new(
    const struct webrtc_AudioSourceInterface_cbs* cbs,
    void* user_data);
WEBRTC_EXPORT webrtc_MediaSourceInterface_SourceState
webrtc_AudioSourceInterface_state(
    const struct webrtc_AudioSourceInterface* self);
WEBRTC_EXPORT int webrtc_AudioSourceInterface_remote(
    const struct webrtc_AudioSourceInterface* self);

// -------------------------
// webrtc::AudioTrackSinkInterface
// -------------------------

// 全コールバックは必須（null 非許容）。
// 呼び出し側は全関数ポインタを非 null で設定しなければならない。
struct webrtc_AudioTrackSinkInterface_cbs {
  void (*OnData)(const void* audio_data,
                 int bits_per_sample,
                 int sample_rate,
                 size_t number_of_channels,
                 size_t number_of_frames,
                 int has_absolute_capture_timestamp_ms,
                 int64_t absolute_capture_timestamp_ms,
                 const struct webrtc_RtpPacketInfos* packet_infos,
                 void* user_data);
  void (*OnDestroy)(void* user_data);
};

WEBRTC_EXPORT struct webrtc_AudioTrackSinkInterface*
webrtc_AudioTrackSinkInterface_new(
    const struct webrtc_AudioTrackSinkInterface_cbs* cbs,
    void* user_data);
WEBRTC_EXPORT void webrtc_AudioTrackSinkInterface_delete(
    struct webrtc_AudioTrackSinkInterface* self);
// sink へ音声データを流す。packet_infos は null であってはならない。
// has_absolute_capture_timestamp_ms が 0 のとき absolute_capture_timestamp_ms は読まない。
WEBRTC_EXPORT void webrtc_AudioTrackSinkInterface_OnData(
    struct webrtc_AudioTrackSinkInterface* self,
    const void* audio_data,
    int bits_per_sample,
    int sample_rate,
    size_t number_of_channels,
    size_t number_of_frames,
    int has_absolute_capture_timestamp_ms,
    int64_t absolute_capture_timestamp_ms,
    const struct webrtc_RtpPacketInfos* packet_infos);

// -------------------------
// webrtc::AudioTrackInterface
// -------------------------

WEBRTC_DECLARE_REFCOUNTED(webrtc_AudioTrackInterface);
WEBRTC_DECLARE_CAST_REFCOUNTED(webrtc_AudioTrackInterface,
                               webrtc_MediaStreamTrackInterface);
WEBRTC_EXPORT void webrtc_AudioTrackInterface_AddSink(
    struct webrtc_AudioTrackInterface* self,
    struct webrtc_AudioTrackSinkInterface* sink);
WEBRTC_EXPORT void webrtc_AudioTrackInterface_RemoveSink(
    struct webrtc_AudioTrackInterface* self,
    struct webrtc_AudioTrackSinkInterface* sink);

// -------------------------
// std::vector<scoped_refptr<webrtc::AudioTrackInterface>>
// -------------------------

WEBRTC_DECLARE_REFCOUNTED_VECTOR(webrtc_AudioTrackInterface);

// -------------------------
// std::vector<scoped_refptr<webrtc::VideoTrackInterface>>
// -------------------------

WEBRTC_DECLARE_REFCOUNTED_VECTOR(webrtc_VideoTrackInterface);

// -------------------------
// webrtc::MediaStreamInterface
// -------------------------

WEBRTC_DECLARE_REFCOUNTED(webrtc_MediaStreamInterface);
WEBRTC_EXPORT struct std_string_unique* webrtc_MediaStreamInterface_id(
    const struct webrtc_MediaStreamInterface* self);
WEBRTC_EXPORT struct webrtc_AudioTrackInterface_refcounted_vector*
webrtc_MediaStreamInterface_GetAudioTracks(
    struct webrtc_MediaStreamInterface* self);
WEBRTC_EXPORT struct webrtc_VideoTrackInterface_refcounted_vector*
webrtc_MediaStreamInterface_GetVideoTracks(
    struct webrtc_MediaStreamInterface* self);
WEBRTC_EXPORT struct webrtc_AudioTrackInterface_refcounted*
webrtc_MediaStreamInterface_FindAudioTrack(
    struct webrtc_MediaStreamInterface* self,
    const char* track_id,
    size_t track_id_len);
WEBRTC_EXPORT struct webrtc_VideoTrackInterface_refcounted*
webrtc_MediaStreamInterface_FindVideoTrack(
    struct webrtc_MediaStreamInterface* self,
    const char* track_id,
    size_t track_id_len);
WEBRTC_EXPORT int8_t webrtc_MediaStreamInterface_AddTrackWithAudioTrack(
    struct webrtc_MediaStreamInterface* self,
    struct webrtc_AudioTrackInterface_refcounted* track);
WEBRTC_EXPORT int8_t webrtc_MediaStreamInterface_AddTrackWithVideoTrack(
    struct webrtc_MediaStreamInterface* self,
    struct webrtc_VideoTrackInterface_refcounted* track);
WEBRTC_EXPORT int8_t webrtc_MediaStreamInterface_RemoveTrackWithAudioTrack(
    struct webrtc_MediaStreamInterface* self,
    struct webrtc_AudioTrackInterface_refcounted* track);
WEBRTC_EXPORT int8_t webrtc_MediaStreamInterface_RemoveTrackWithVideoTrack(
    struct webrtc_MediaStreamInterface* self,
    struct webrtc_VideoTrackInterface_refcounted* track);

#if defined(__cplusplus)
}
#endif
