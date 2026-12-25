# C++ の enum にある未公開の値を Rust の enum に追加する

- Created: 2026-12-25
- Completed: 2026-12-25
- Branch: feature/add-missing-enum-variants
- Polished: {YYYY-MM-DD}

## 目的

`MediaType`、`IceTransportsType`、`RtpTransceiverDirection` の Rust の enum は、対応する libwebrtc の C++ enum が持つ値をすべて表現できていない。C API に定数が公開されていない値は `Unknown(i32)` として扱うしかなく、C++ で定義された既知の値が `Unknown` に入ることになる。C API の定数と Rust の variant を追加し、これらの enum が C++ enum の値をすべて表現できるようにする。

## 現状

- `src/api/media_types.rs` の `MediaType` は `Audio` / `Video` / `Unknown(i32)` を持つ。libwebrtc の `webrtc::MediaType` (`api/media_types.h`) は `AUDIO` / `VIDEO` / `DATA` / `UNSUPPORTED` / `ANY` を持つが、C API (`webrtc/src/webrtc_c/api/media_types.h`) は `webrtc_MediaType_AUDIO` と `webrtc_MediaType_VIDEO` のみ公開している
- `src/api/peer_connection.rs` の `IceTransportsType` は `Relay` / `Unknown(i32)` を持つ。libwebrtc の `webrtc::PeerConnectionInterface::IceTransportsType` (`api/peer_connection_interface.h`) は `kNone` / `kRelay` / `kNoHost` / `kAll` を持つが、C API (`webrtc/src/webrtc_c/api/peer_connection_interface.h`) は `webrtc_PeerConnectionInterface_IceTransportsType_kRelay` のみ公開している
- `src/api/rtp.rs` の `RtpTransceiverDirection` は `SendRecv` / `SendOnly` / `RecvOnly` / `Unknown(i32)` を持つ。libwebrtc の `webrtc::RtpTransceiverDirection` (`api/rtp_transceiver_direction.h`) は `kSendRecv` / `kSendOnly` / `kRecvOnly` / `kInactive` / `kStopped` を持つが、C API (`webrtc/src/webrtc_c/api/rtp_transceiver_direction.h`) は前 3 つのみ公開している
- これらの enum を扱う C API は、現在は値を引数として受け取る関数だけを持つ (`GetRtpSenderCapabilities` / `RTCConfiguration_set_type` / `RtpTransceiverInit_set_direction` など)
- `DtlsTransportState::kNumValues` と `AudioEncoder::CodecType::kMaxLoggedAudioCodecTypes` は列挙子だが、実際の値として設定されないセンチネルなので対象外とする

## 設計方針

- C API に不足している定数を追加する
  - `webrtc_MediaType_DATA` / `webrtc_MediaType_UNSUPPORTED` / `webrtc_MediaType_ANY`
  - `webrtc_PeerConnectionInterface_IceTransportsType_kNone` / `webrtc_PeerConnectionInterface_IceTransportsType_kNoHost` / `webrtc_PeerConnectionInterface_IceTransportsType_kAll`
  - `webrtc_RtpTransceiverDirection_kInactive` / `webrtc_RtpTransceiverDirection_kStopped`
  - 各定数は対応する C++ の列挙子から定義する
- Rust の enum に variant を追加する
  - `MediaType` に `Data` / `Unsupported` / `Any`
  - `IceTransportsType` に `None` / `NoHost` / `All`
  - `RtpTransceiverDirection` に `Inactive` / `Stopped`
- `from_raw` / `to_raw` に追加した variant と C API 定数の対応を追加する
- `Unknown(i32)` は C++ enum にも存在しない未知の値のために残す
- `src/tests.rs` に追加した variant と C API 定数の往復テストを追加する
- `CHANGES.md` の `## develop` に `[ADD]` を追加する

## 完了条件

- `MediaType`、`IceTransportsType`、`RtpTransceiverDirection` が C++ enum のすべての列挙子に対応する variant を持つ
- 追加した C API 定数が対応する C++ の列挙子を指す
- 追加した variant と C API 定数の `from_raw` / `to_raw` の往復がテストで確認されている
- `cargo test --workspace --features source-build`、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`python3 webrtc/run.py format --check` が成功する
- `CHANGES.md` の `## develop` に `[ADD]` が記載されている

## 変更対象

- `webrtc/src/webrtc_c/api/media_types.h`、`webrtc/src/webrtc_c/api/media_types.cc`
- `webrtc/src/webrtc_c/api/peer_connection_interface.h`、`webrtc/src/webrtc_c/api/peer_connection_interface.cc`
- `webrtc/src/webrtc_c/api/rtp_transceiver_direction.h`、`webrtc/src/webrtc_c/api/rtp_transceiver_direction.cc`
- `src/api/media_types.rs`、`src/api/peer_connection.rs`、`src/api/rtp.rs`
- `src/tests.rs`
- `CHANGES.md`

## 関連 issue

- `0131-change-unify-enum-raw-api.md`

## 解決方法

- `webrtc_MediaType_DATA` / `webrtc_MediaType_UNSUPPORTED` / `webrtc_MediaType_ANY`、`webrtc_PeerConnectionInterface_IceTransportsType_kNone` / `webrtc_PeerConnectionInterface_IceTransportsType_kNoHost` / `webrtc_PeerConnectionInterface_IceTransportsType_kAll`、`webrtc_RtpTransceiverDirection_kInactive` / `webrtc_RtpTransceiverDirection_kStopped` を C API に追加した
- `MediaType` に `Data` / `Unsupported` / `Any`、`IceTransportsType` に `None` / `NoHost` / `All`、`RtpTransceiverDirection` に `Inactive` / `Stopped` を追加し、`from_raw` / `to_raw` を C API 定数に対応させた
- 追加した variant と C API 定数の往復テストを追加した
- `CHANGES.md` の `## develop` に `[ADD]` を追加した
