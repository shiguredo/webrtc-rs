#include "win32_socket_init.h"

#include <assert.h>

#include "../common.h"

// WebRTC
#include <rtc_base/win32_socket_init.h>

extern "C" {
WEBRTC_EXPORT struct webrtc_WinsockInitializer*
webrtc_WinsockInitializer_new() {
  auto initializer = new webrtc::WinsockInitializer();
  return reinterpret_cast<struct webrtc_WinsockInitializer*>(initializer);
}

WEBRTC_EXPORT void webrtc_WinsockInitializer_delete(
    struct webrtc_WinsockInitializer* self) {
  assert(self != nullptr);
  auto initializer = reinterpret_cast<webrtc::WinsockInitializer*>(self);
  delete initializer;
}

WEBRTC_EXPORT int webrtc_WinsockInitializer_error(
    struct webrtc_WinsockInitializer* self) {
  assert(self != nullptr);
  auto initializer = reinterpret_cast<webrtc::WinsockInitializer*>(self);
  return initializer->error();
}
}
