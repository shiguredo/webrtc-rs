#pragma once

#include <stddef.h>
#include <stdint.h>

#include "../common.h"
#include "../std.h"

#if defined(__cplusplus)
extern "C" {
#endif

// -------------------------
// webrtc::FrameTransformerInterface
// -------------------------

WEBRTC_DECLARE_REFCOUNTED(webrtc_FrameTransformerInterface);

struct webrtc_TransformableFrameInterface;

// 全コールバックは必須（null 非許容）。
// 呼び出し側は全関数ポインタを非 null で設定しなければならない。
// 各コールバック名は元の C++ のメソッド名と一致させる。
struct webrtc_FrameTransformerInterface_cbs {
  // 変換処理を実行する。フレームの所有権は呼び出し側へ移るため、
  // 配送する場合は webrtc_TransformedFrameCallback_OnTransformedFrame を、
  // 破棄する場合は webrtc_TransformableFrameInterface_unique_delete を呼ぶこと。
  void (*Transform)(struct webrtc_TransformableFrameInterface_unique* frame,
                    void* user_data);
  void (*RegisterTransformedFrameCallback)(
      struct webrtc_TransformedFrameCallback_refcounted* callback,
      void* user_data);
  void (*RegisterTransformedFrameSinkCallback)(
      struct webrtc_TransformedFrameCallback_refcounted* callback,
      uint32_t ssrc,
      void* user_data);
  void (*UnregisterTransformedFrameCallback)(void* user_data);
  void (*UnregisterTransformedFrameSinkCallback)(uint32_t ssrc,
                                                 void* user_data);
  void (*OnDestroy)(void* user_data);
};

WEBRTC_EXPORT struct webrtc_FrameTransformerInterface_refcounted*
webrtc_FrameTransformerInterface_new(
    const struct webrtc_FrameTransformerInterface_cbs* cbs,
    void* user_data);

// -------------------------
// webrtc::RtpTimestampInfo
// (std::variant<RtpTimestampWithOffset, RtpTimestampWithoutOffset>)
// -------------------------

// ヒープ確保したコピーを返し、webrtc_RtpTimestampInfo_unique_delete で破棄する。
WEBRTC_DECLARE_VARIANT(webrtc_RtpTimestampInfo);

// 各 alternative の値。アクティブでない場合は null。戻り値は借用 (delete しない)。
WEBRTC_EXPORT struct webrtc_RtpTimestampWithOffset*
webrtc_RtpTimestampInfo_get_RtpTimestampWithOffset(
    struct webrtc_RtpTimestampInfo* self);
WEBRTC_EXPORT struct webrtc_RtpTimestampWithoutOffset*
webrtc_RtpTimestampInfo_get_RtpTimestampWithoutOffset(
    struct webrtc_RtpTimestampInfo* self);
// alternative の C 型。フィールドへは get_field 規約でアクセスする。
struct webrtc_RtpTimestampWithOffset;
WEBRTC_EXPORT uint32_t webrtc_RtpTimestampWithOffset_get_value(
    const struct webrtc_RtpTimestampWithOffset* self);
struct webrtc_RtpTimestampWithoutOffset;
WEBRTC_EXPORT uint32_t webrtc_RtpTimestampWithoutOffset_get_value(
    const struct webrtc_RtpTimestampWithoutOffset* self);

// -------------------------
// webrtc::TransformableFrameInterface
// -------------------------

WEBRTC_DECLARE_UNIQUE(webrtc_TransformableFrameInterface);

WEBRTC_EXPORT void webrtc_TransformableFrameInterface_GetData(
    const struct webrtc_TransformableFrameInterface* self,
    const uint8_t** out_data,
    size_t* out_len);
WEBRTC_EXPORT void webrtc_TransformableFrameInterface_SetData(
    struct webrtc_TransformableFrameInterface* self,
    const uint8_t* data,
    size_t size);
WEBRTC_EXPORT uint8_t webrtc_TransformableFrameInterface_GetPayloadType(
    const struct webrtc_TransformableFrameInterface* self);
WEBRTC_EXPORT int webrtc_TransformableFrameInterface_CanSetPayloadType(
    const struct webrtc_TransformableFrameInterface* self);
WEBRTC_EXPORT void webrtc_TransformableFrameInterface_SetPayloadType(
    struct webrtc_TransformableFrameInterface* self,
    uint8_t payload_type);
WEBRTC_EXPORT uint32_t webrtc_TransformableFrameInterface_GetSsrc(
    const struct webrtc_TransformableFrameInterface* self);
// std::variant<RtpTimestampWithOffset, RtpTimestampWithoutOffset> のコピーを返す。
// 破棄は webrtc_RtpTimestampInfo_unique_delete で行う。
WEBRTC_EXPORT struct webrtc_RtpTimestampInfo_unique*
webrtc_TransformableFrameInterface_GetRtpTimestampInfo(
    const struct webrtc_TransformableFrameInterface* self);
WEBRTC_EXPORT void webrtc_TransformableFrameInterface_SetRTPTimestamp(
    struct webrtc_TransformableFrameInterface* self,
    uint32_t rtp_timestamp_with_offset);
typedef int webrtc_TransformableFrameInterface_Direction;
WEBRTC_EXPORT extern const int
    webrtc_TransformableFrameInterface_Direction_kUnknown;
WEBRTC_EXPORT extern const int
    webrtc_TransformableFrameInterface_Direction_kReceiver;
WEBRTC_EXPORT extern const int
    webrtc_TransformableFrameInterface_Direction_kSender;
WEBRTC_EXPORT webrtc_TransformableFrameInterface_Direction
webrtc_TransformableFrameInterface_GetDirection(
    const struct webrtc_TransformableFrameInterface* self);
WEBRTC_EXPORT struct std_string_unique*
webrtc_TransformableFrameInterface_GetMimeType(
    const struct webrtc_TransformableFrameInterface* self);
// 各 optional は int* out_has に 0 か 1 を設定し、値はマイクロ秒で返す。
WEBRTC_EXPORT void webrtc_TransformableFrameInterface_ReceiveTime(
    const struct webrtc_TransformableFrameInterface* self,
    int* out_has,
    int64_t* timestamp_us);
WEBRTC_EXPORT void webrtc_TransformableFrameInterface_GetPresentationTimestamp(
    const struct webrtc_TransformableFrameInterface* self,
    int* out_has,
    int64_t* timestamp_us);
WEBRTC_EXPORT void webrtc_TransformableFrameInterface_CaptureTime(
    const struct webrtc_TransformableFrameInterface* self,
    int* out_has,
    int64_t* timestamp_us);
WEBRTC_EXPORT int webrtc_TransformableFrameInterface_CanSetCaptureTime(
    const struct webrtc_TransformableFrameInterface* self);
WEBRTC_EXPORT void webrtc_TransformableFrameInterface_SetCaptureTime(
    struct webrtc_TransformableFrameInterface* self,
    int has,
    const int64_t* timestamp_us);
WEBRTC_EXPORT void webrtc_TransformableFrameInterface_SenderCaptureTimeOffset(
    const struct webrtc_TransformableFrameInterface* self,
    int* out_has,
    int64_t* delta_us);

// -------------------------
// webrtc::TransformableVideoFrameInterface
// -------------------------

struct webrtc_TransformableVideoFrameInterface;

WEBRTC_DECLARE_CAST(webrtc_TransformableFrameInterface,
                    webrtc_TransformableVideoFrameInterface);
WEBRTC_DECLARE_CAST_CONST(webrtc_TransformableFrameInterface,
                          webrtc_TransformableVideoFrameInterface);

WEBRTC_EXPORT int webrtc_TransformableVideoFrameInterface_IsKeyFrame(
    const struct webrtc_TransformableVideoFrameInterface* self);
// std::optional<std::string>。値がある場合はヒープ確保したコピーを
// out_value に返し、呼び出し側が std_string_unique_delete で破棄する。
WEBRTC_EXPORT void webrtc_TransformableVideoFrameInterface_Rid(
    const struct webrtc_TransformableVideoFrameInterface* self,
    int* out_has,
    struct std_string_unique** out_value);
WEBRTC_EXPORT struct webrtc_VideoFrameMetadata*
webrtc_TransformableVideoFrameInterface_Metadata(
    const struct webrtc_TransformableVideoFrameInterface* self);
WEBRTC_EXPORT void webrtc_TransformableVideoFrameInterface_SetMetadata(
    struct webrtc_TransformableVideoFrameInterface* self,
    const struct webrtc_VideoFrameMetadata* metadata);

// -------------------------
// webrtc::TransformableAudioFrameInterface
// -------------------------

struct webrtc_TransformableAudioFrameInterface;

WEBRTC_DECLARE_CAST(webrtc_TransformableFrameInterface,
                    webrtc_TransformableAudioFrameInterface);
WEBRTC_DECLARE_CAST_CONST(webrtc_TransformableFrameInterface,
                          webrtc_TransformableAudioFrameInterface);

typedef int webrtc_TransformableAudioFrameInterface_FrameType;
WEBRTC_EXPORT extern const int
    webrtc_TransformableAudioFrameInterface_FrameType_kEmptyFrame;
WEBRTC_EXPORT extern const int
    webrtc_TransformableAudioFrameInterface_FrameType_kAudioFrameSpeech;
WEBRTC_EXPORT extern const int
    webrtc_TransformableAudioFrameInterface_FrameType_kAudioFrameCN;

// std::span のデータを借用して返す。呼び出し側は解放しない。
WEBRTC_EXPORT void
webrtc_TransformableAudioFrameInterface_GetContributingSources(
    const struct webrtc_TransformableAudioFrameInterface* self,
    const uint32_t** out_data,
    size_t* out_len);
// std::optional<uint16_t> を返す。
WEBRTC_EXPORT void webrtc_TransformableAudioFrameInterface_SequenceNumber(
    const struct webrtc_TransformableAudioFrameInterface* self,
    int* out_has,
    uint16_t* out_value);
// std::optional<uint64_t> を返す。
WEBRTC_EXPORT void
webrtc_TransformableAudioFrameInterface_AbsoluteCaptureTimestamp(
    const struct webrtc_TransformableAudioFrameInterface* self,
    int* out_has,
    uint64_t* out_value);
WEBRTC_EXPORT webrtc_TransformableAudioFrameInterface_FrameType
webrtc_TransformableAudioFrameInterface_Type(
    const struct webrtc_TransformableAudioFrameInterface* self);
// std::optional<uint8_t> を返す。
WEBRTC_EXPORT void webrtc_TransformableAudioFrameInterface_AudioLevel(
    const struct webrtc_TransformableAudioFrameInterface* self,
    int* out_has,
    uint8_t* out_value);
WEBRTC_EXPORT int webrtc_TransformableAudioFrameInterface_CanSetAudioLevel(
    const struct webrtc_TransformableAudioFrameInterface* self);
WEBRTC_EXPORT void webrtc_TransformableAudioFrameInterface_SetAudioLevel(
    struct webrtc_TransformableAudioFrameInterface* self,
    int has,
    const uint8_t* audio_level_dbov);

// -------------------------
// webrtc::TransformedFrameCallback
// -------------------------

WEBRTC_DECLARE_REFCOUNTED(webrtc_TransformedFrameCallback);

// frame の所有権を引き継いで OnTransformedFrame を呼ぶ。
WEBRTC_EXPORT void webrtc_TransformedFrameCallback_OnTransformedFrame(
    struct webrtc_TransformedFrameCallback* self,
    struct webrtc_TransformableFrameInterface_unique* frame);
// 以降のフレームで Transform を経由した変換を行わないよう要求する。
WEBRTC_EXPORT void webrtc_TransformedFrameCallback_StartShortCircuiting(
    struct webrtc_TransformedFrameCallback* self);
// StartShortCircuiting による要求を取り消す。
WEBRTC_EXPORT void webrtc_TransformedFrameCallback_StopShortCircuiting(
    struct webrtc_TransformedFrameCallback* self);

#if defined(__cplusplus)
}
#endif
