#pragma once

#include "../common.h"

#if defined(__cplusplus)
extern "C" {
#endif

// -------------------------
// webrtc::RtpTransceiverDirection
// -------------------------

WEBRTC_EXPORT extern const int webrtc_RtpTransceiverDirection_kSendRecv;
WEBRTC_EXPORT extern const int webrtc_RtpTransceiverDirection_kSendOnly;
WEBRTC_EXPORT extern const int webrtc_RtpTransceiverDirection_kRecvOnly;
WEBRTC_EXPORT extern const int webrtc_RtpTransceiverDirection_kInactive;
WEBRTC_EXPORT extern const int webrtc_RtpTransceiverDirection_kStopped;

#if defined(__cplusplus)
}
#endif
