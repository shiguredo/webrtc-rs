#pragma once

#include <stddef.h>
#include <stdint.h>

#include "../common.h"
#include "../std.h"

#if defined(__cplusplus)
extern "C" {
#endif

// -------------------------
// webrtc::CodecParameterMap
// -------------------------

// コーデックパラメータの借用ハンドル。所有権を持たない。
struct webrtc_CodecParameterMap;
WEBRTC_EXPORT void webrtc_CodecParameterMap_set(
    struct webrtc_CodecParameterMap* self,
    const char* key,
    size_t key_len,
    const char* value,
    size_t value_len);
WEBRTC_EXPORT int webrtc_CodecParameterMap_size(
    const struct webrtc_CodecParameterMap* self);
// キーが存在する場合は 1、存在しない場合は 0 を返す。
WEBRTC_EXPORT int webrtc_CodecParameterMap_contains(
    const struct webrtc_CodecParameterMap* self,
    const char* key,
    size_t key_len);
// キーに対応する値への参照を返す。存在しないキーを渡してはならない。
// 返した参照は、借用元のマップに要素を追加・削除するまで有効。
WEBRTC_EXPORT struct std_string* webrtc_CodecParameterMap_at(
    struct webrtc_CodecParameterMap* self,
    const char* key,
    size_t key_len);
WEBRTC_EXPORT const struct std_string* webrtc_CodecParameterMap_at_const(
    const struct webrtc_CodecParameterMap* self,
    const char* key,
    size_t key_len);

struct webrtc_CodecParameterMap_iter;
// イテレータが生存している間は、借用元のマップを変更・破棄してはならない。
WEBRTC_EXPORT struct webrtc_CodecParameterMap_iter*
webrtc_CodecParameterMap_iter_new(const struct webrtc_CodecParameterMap* map);
WEBRTC_EXPORT void webrtc_CodecParameterMap_iter_delete(
    struct webrtc_CodecParameterMap_iter* iter);
// イテレータを一つ進めて、キーと値を新しく確保して返す。
WEBRTC_EXPORT int webrtc_CodecParameterMap_iter_next(
    struct webrtc_CodecParameterMap_iter* iter,
    struct std_string_unique** key,
    struct std_string_unique** value);

// -------------------------
// webrtc::RtpCodec
// -------------------------

struct webrtc_RtpCodec;
WEBRTC_EXPORT struct webrtc_RtpCodec* webrtc_RtpCodec_new();
WEBRTC_EXPORT void webrtc_RtpCodec_delete(struct webrtc_RtpCodec* self);
WEBRTC_EXPORT void webrtc_RtpCodec_set_kind(struct webrtc_RtpCodec* self,
                                            int kind);
WEBRTC_EXPORT struct std_string* webrtc_RtpCodec_get_name(
    struct webrtc_RtpCodec* self);
WEBRTC_EXPORT const struct std_string* webrtc_RtpCodec_get_name_const(
    const struct webrtc_RtpCodec* self);
WEBRTC_EXPORT void webrtc_RtpCodec_set_name(struct webrtc_RtpCodec* self,
                                            const char* name,
                                            size_t name_len);
WEBRTC_EXPORT void webrtc_RtpCodec_get_clock_rate(
    const struct webrtc_RtpCodec* self,
    int* out_has,
    int* out_value);
WEBRTC_EXPORT void webrtc_RtpCodec_set_clock_rate(struct webrtc_RtpCodec* self,
                                                  int has,
                                                  const int* value);
WEBRTC_EXPORT void webrtc_RtpCodec_get_num_channels(
    const struct webrtc_RtpCodec* self,
    int* out_has,
    int* out_value);
WEBRTC_EXPORT void webrtc_RtpCodec_set_num_channels(
    struct webrtc_RtpCodec* self,
    int has,
    const int* value);
WEBRTC_EXPORT struct webrtc_CodecParameterMap* webrtc_RtpCodec_get_parameters(
    struct webrtc_RtpCodec* self);
WEBRTC_EXPORT const struct webrtc_CodecParameterMap*
webrtc_RtpCodec_get_parameters_const(const struct webrtc_RtpCodec* self);

// -------------------------
// webrtc::RtpCodecCapability
// -------------------------

WEBRTC_DECLARE_VECTOR(webrtc_RtpCodecCapability);
WEBRTC_DECLARE_CAST(webrtc_RtpCodecCapability, webrtc_RtpCodec);
WEBRTC_DECLARE_CAST_CONST(webrtc_RtpCodecCapability, webrtc_RtpCodec);
WEBRTC_EXPORT struct webrtc_RtpCodecCapability* webrtc_RtpCodecCapability_new();
WEBRTC_EXPORT void webrtc_RtpCodecCapability_delete(
    struct webrtc_RtpCodecCapability* self);

// -------------------------
// webrtc::RtpCapabilities
// -------------------------

struct webrtc_RtpCapabilities;
WEBRTC_EXPORT void webrtc_RtpCapabilities_delete(
    struct webrtc_RtpCapabilities* self);
WEBRTC_EXPORT struct webrtc_RtpCodecCapability_vector*
webrtc_RtpCapabilities_get_codecs(struct webrtc_RtpCapabilities* self);

// -------------------------
// webrtc::Resolution
// -------------------------

struct webrtc_Resolution;
WEBRTC_EXPORT struct webrtc_Resolution* webrtc_Resolution_new();
WEBRTC_EXPORT void webrtc_Resolution_delete(struct webrtc_Resolution* self);
WEBRTC_EXPORT int webrtc_Resolution_get_width(
    const struct webrtc_Resolution* self);
WEBRTC_EXPORT void webrtc_Resolution_set_width(struct webrtc_Resolution* self,
                                               int width);
WEBRTC_EXPORT int webrtc_Resolution_get_height(
    const struct webrtc_Resolution* self);
WEBRTC_EXPORT void webrtc_Resolution_set_height(struct webrtc_Resolution* self,
                                                int height);

// -------------------------
// webrtc::RtpEncodingParameters
// -------------------------

WEBRTC_DECLARE_VECTOR(webrtc_RtpEncodingParameters);
WEBRTC_EXPORT struct webrtc_RtpEncodingParameters*
webrtc_RtpEncodingParameters_new();
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_delete(
    struct webrtc_RtpEncodingParameters*);

WEBRTC_EXPORT void webrtc_RtpEncodingParameters_set_rid(
    struct webrtc_RtpEncodingParameters*,
    const char* rid,
    size_t rid_len);
WEBRTC_EXPORT struct std_string* webrtc_RtpEncodingParameters_get_rid(
    struct webrtc_RtpEncodingParameters* self);
WEBRTC_EXPORT const struct std_string*
webrtc_RtpEncodingParameters_get_rid_const(
    const struct webrtc_RtpEncodingParameters* self);

WEBRTC_EXPORT void webrtc_RtpEncodingParameters_get_ssrc(
    const struct webrtc_RtpEncodingParameters* self,
    int* out_has,
    uint32_t* out_value);
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_set_ssrc(
    struct webrtc_RtpEncodingParameters* self,
    int has,
    const uint32_t* value);

WEBRTC_EXPORT void webrtc_RtpEncodingParameters_get_max_bitrate_bps(
    const struct webrtc_RtpEncodingParameters* self,
    int* out_has,
    int* out_value);
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_set_max_bitrate_bps(
    struct webrtc_RtpEncodingParameters* self,
    int has,
    const int* value);

WEBRTC_EXPORT void webrtc_RtpEncodingParameters_get_min_bitrate_bps(
    const struct webrtc_RtpEncodingParameters* self,
    int* out_has,
    int* out_value);
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_set_min_bitrate_bps(
    struct webrtc_RtpEncodingParameters* self,
    int has,
    const int* value);

WEBRTC_EXPORT void webrtc_RtpEncodingParameters_get_max_framerate(
    const struct webrtc_RtpEncodingParameters* self,
    int* out_has,
    double* out_value);
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_set_max_framerate(
    struct webrtc_RtpEncodingParameters* self,
    int has,
    const double* value);

WEBRTC_EXPORT void webrtc_RtpEncodingParameters_get_scale_resolution_down_by(
    const struct webrtc_RtpEncodingParameters* self,
    int* out_has,
    double* out_value);
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_set_scale_resolution_down_by(
    struct webrtc_RtpEncodingParameters* self,
    int has,
    const double* value);

WEBRTC_EXPORT void webrtc_RtpEncodingParameters_get_scale_resolution_down_to(
    const struct webrtc_RtpEncodingParameters* self,
    int* out_has,
    struct webrtc_Resolution* out_value);
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_set_scale_resolution_down_to(
    struct webrtc_RtpEncodingParameters* self,
    int has,
    const struct webrtc_Resolution* value);

WEBRTC_EXPORT int webrtc_RtpEncodingParameters_get_active(
    const struct webrtc_RtpEncodingParameters* self);
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_set_active(
    struct webrtc_RtpEncodingParameters* self,
    int active);

WEBRTC_EXPORT int webrtc_RtpEncodingParameters_get_adaptive_ptime(
    const struct webrtc_RtpEncodingParameters* self);
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_set_adaptive_ptime(
    struct webrtc_RtpEncodingParameters* self,
    int adaptive_ptime);

WEBRTC_EXPORT void webrtc_RtpEncodingParameters_get_scalability_mode(
    struct webrtc_RtpEncodingParameters* self,
    int* out_has,
    struct std_string** out_value);
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_get_scalability_mode_const(
    const struct webrtc_RtpEncodingParameters* self,
    int* out_has,
    const struct std_string** out_value);
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_set_scalability_mode(
    struct webrtc_RtpEncodingParameters* self,
    int has,
    const char* value,
    size_t value_len);

WEBRTC_EXPORT void webrtc_RtpEncodingParameters_get_codec(
    struct webrtc_RtpEncodingParameters* self,
    int* out_has,
    struct webrtc_RtpCodec** out_value);
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_get_codec_const(
    const struct webrtc_RtpEncodingParameters* self,
    int* out_has,
    const struct webrtc_RtpCodec** out_value);
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_set_codec(
    struct webrtc_RtpEncodingParameters* self,
    int has,
    const struct webrtc_RtpCodec* value);

WEBRTC_EXPORT double webrtc_RtpEncodingParameters_get_bitrate_priority(
    const struct webrtc_RtpEncodingParameters* self);
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_set_bitrate_priority(
    struct webrtc_RtpEncodingParameters* self,
    double value);

WEBRTC_EXPORT int webrtc_RtpEncodingParameters_get_network_priority(
    const struct webrtc_RtpEncodingParameters* self);
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_set_network_priority(
    struct webrtc_RtpEncodingParameters* self,
    int value);

WEBRTC_EXPORT int webrtc_RtpEncodingParameters_get_request_key_frame(
    const struct webrtc_RtpEncodingParameters* self);
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_set_request_key_frame(
    struct webrtc_RtpEncodingParameters* self,
    int request_key_frame);

WEBRTC_EXPORT void webrtc_RtpEncodingParameters_get_num_temporal_layers(
    const struct webrtc_RtpEncodingParameters* self,
    int* out_has,
    int* out_value);
WEBRTC_EXPORT void webrtc_RtpEncodingParameters_set_num_temporal_layers(
    struct webrtc_RtpEncodingParameters* self,
    int has,
    const int* value);

WEBRTC_EXPORT struct webrtc_RtpEncodingParameters_vector*
webrtc_RtpEncodingParameters_vector_clone(
    const struct webrtc_RtpEncodingParameters_vector* src);

WEBRTC_EXPORT extern const double webrtc_kDefaultBitratePriority;

// -------------------------
// webrtc::DegradationPreference
// -------------------------

WEBRTC_EXPORT extern const int
    webrtc_DegradationPreference_MAINTAIN_FRAMERATE_AND_RESOLUTION;
WEBRTC_EXPORT extern const int webrtc_DegradationPreference_MAINTAIN_FRAMERATE;
WEBRTC_EXPORT extern const int webrtc_DegradationPreference_MAINTAIN_RESOLUTION;
WEBRTC_EXPORT extern const int webrtc_DegradationPreference_BALANCED;

// -------------------------
// webrtc::RtpParameters
// -------------------------

struct webrtc_RtpParameters;
WEBRTC_EXPORT struct webrtc_RtpParameters* webrtc_RtpParameters_new();
WEBRTC_EXPORT void webrtc_RtpParameters_delete(
    struct webrtc_RtpParameters* self);

WEBRTC_EXPORT struct std_string* webrtc_RtpParameters_get_transaction_id(
    struct webrtc_RtpParameters* self);
WEBRTC_EXPORT void webrtc_RtpParameters_set_transaction_id(
    struct webrtc_RtpParameters* self,
    const char* value,
    size_t value_len);

WEBRTC_EXPORT struct std_string* webrtc_RtpParameters_get_mid(
    struct webrtc_RtpParameters* self);
WEBRTC_EXPORT void webrtc_RtpParameters_set_mid(
    struct webrtc_RtpParameters* self,
    const char* value,
    size_t value_len);

WEBRTC_EXPORT struct webrtc_RtpEncodingParameters_vector*
webrtc_RtpParameters_get_encodings(struct webrtc_RtpParameters* self);
WEBRTC_EXPORT void webrtc_RtpParameters_set_encodings(
    struct webrtc_RtpParameters* self,
    const struct webrtc_RtpEncodingParameters_vector* encodings);

WEBRTC_EXPORT void webrtc_RtpParameters_get_degradation_preference(
    const struct webrtc_RtpParameters* self,
    int* out_has,
    int* out_value);
WEBRTC_EXPORT void webrtc_RtpParameters_set_degradation_preference(
    struct webrtc_RtpParameters* self,
    int has,
    const int* value);

#if defined(__cplusplus)
}
#endif
