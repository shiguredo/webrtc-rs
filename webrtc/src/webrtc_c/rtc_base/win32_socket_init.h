#pragma once

#include "../common.h"

#if defined(__cplusplus)
extern "C" {
#endif

// -------------------------
// webrtc::WinsockInitializer
// -------------------------

struct webrtc_WinsockInitializer;

// webrtc::WinsockInitializer のインスタンスを生成し、Winsock を初期化する。
// 生成したインスタンスは webrtc_WinsockInitializer_delete() で解放すること。
WEBRTC_EXPORT struct webrtc_WinsockInitializer* webrtc_WinsockInitializer_new();
// webrtc_WinsockInitializer_new() で生成したインスタンスを解放し、
// Winsock を解放する。
WEBRTC_EXPORT void webrtc_WinsockInitializer_delete(
    struct webrtc_WinsockInitializer* self);
// WSAStartup の戻り値を返す。0 の場合は成功。
WEBRTC_EXPORT int webrtc_WinsockInitializer_error(
    struct webrtc_WinsockInitializer* self);

#if defined(__cplusplus)
}
#endif
