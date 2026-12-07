#pragma once

#include <stddef.h>
#include <stdint.h>

#include "common.h"

#if defined(__cplusplus)
extern "C" {
#endif

// -------------------------
// std::string
// -------------------------

WEBRTC_DECLARE_UNIQUE(std_string);
WEBRTC_EXPORT size_t std_string_size(const struct std_string* self);
WEBRTC_EXPORT const char* std_string_c_str(const struct std_string* self);
WEBRTC_EXPORT void std_string_append(struct std_string* self,
                                     const char* str,
                                     size_t len);
WEBRTC_EXPORT struct std_string_unique* std_string_new_empty();
WEBRTC_EXPORT struct std_string_unique* std_string_new_from_cstr(
    const char* str);
WEBRTC_EXPORT struct std_string_unique* std_string_new_from_bytes(
    const char* bytes,
    size_t len);

// -------------------------
// std::vector<T>
// -------------------------

WEBRTC_DECLARE_VECTOR(std_string);

// -------------------------
// std::vector<uint32_t>
// -------------------------

WEBRTC_DECLARE_VECTOR(webrtc_uint32);
WEBRTC_EXPORT uint32_t webrtc_uint32_value(const struct webrtc_uint32* self);
WEBRTC_EXPORT void webrtc_uint32_vector_push_back_value(
    struct webrtc_uint32_vector* self,
    uint32_t value);

// -------------------------
// std::map<std::string, std::string>
// -------------------------

// std::map<std::string, std::string> の借用ハンドル。所有権を持たない。
struct std_map_string_string;
WEBRTC_EXPORT void std_map_string_string_set(struct std_map_string_string* self,
                                             const char* key,
                                             size_t key_len,
                                             const char* value,
                                             size_t value_len);
WEBRTC_EXPORT int std_map_string_string_size(
    const struct std_map_string_string* self);

struct std_map_string_string_iter;
// イテレータが生存している間は、借用元のマップを変更・破棄してはならない。
WEBRTC_EXPORT struct std_map_string_string_iter* std_map_string_string_iter_new(
    const struct std_map_string_string* map);
WEBRTC_EXPORT void std_map_string_string_iter_delete(
    struct std_map_string_string_iter* iter);
WEBRTC_EXPORT int std_map_string_string_iter_next(
    struct std_map_string_string_iter* iter,
    struct std_string_unique** key,
    struct std_string_unique** value);

#if defined(__cplusplus)
}
#endif
