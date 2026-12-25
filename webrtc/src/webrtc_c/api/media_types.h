#pragma once

#include "../common.h"

#if defined(__cplusplus)
extern "C" {
#endif

// -------------------------
// webrtc::MediaType
// -------------------------

WEBRTC_EXPORT extern const int webrtc_MediaType_AUDIO;
WEBRTC_EXPORT extern const int webrtc_MediaType_VIDEO;
WEBRTC_EXPORT extern const int webrtc_MediaType_DATA;
WEBRTC_EXPORT extern const int webrtc_MediaType_UNSUPPORTED;
WEBRTC_EXPORT extern const int webrtc_MediaType_ANY;

#if defined(__cplusplus)
}
#endif
