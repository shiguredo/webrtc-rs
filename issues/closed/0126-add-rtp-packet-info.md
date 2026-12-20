# RtpPacketInfos と RtpPacketInfo を C API で公開する

- Created: 2026-12-17
- Completed: 2026-12-21
- Branch: feature/add-rtp-packet-info
- Polished: {YYYY-MM-DD}

## 目的

libwebrtc の `webrtc::RtpPacketInfos` (`api/rtp_packet_infos.h`) は、音声・映像フレームを組み立てた RTP パケットの情報を保持する。各パケットの情報は `webrtc::RtpPacketInfo` (`api/rtp_packet_info.h`) が持ち、SSRC / CSRC / sequence number / RTP timestamp / 受信時刻 / audio level / 絶対キャプチャ時刻を取得できる。

webrtc-rs はこれらの型を公開していないため、フレームに付随するパケット情報を利用できない。C API と Rust API に追加する。

## 現状

- `webrtc::RtpPacketInfos` は `RtpPacketInfo` のベクタを内部に持つ値型で、`size` / `empty` / `operator[]` を持つ
- `webrtc::RtpPacketInfo` は `ssrc` / `sequence_number` / `csrcs` / `rtp_timestamp` / `receive_time` / `audio_level` / `absolute_capture_time` / `local_capture_clock_offset` の getter と setter を持つ
- `webrtc::AbsoluteCaptureTime` (`api/rtp_headers.h`) は `absolute_capture_timestamp` と `estimated_capture_clock_offset` を持つ struct
- webrtc-rs の C ラッパーにも Rust API にも、これらの型は無い

## 設計方針

`webrtc/RULES.md` に従い、C++ の型と関数をそのまま写す。

- `webrtc_c/api/rtp_packet_info.h` に `webrtc_RtpPacketInfo` を追加する
  - デフォルトコンストラクタとデストラクタ
  - 各フィールドの getter / setter を C++ と同じ名前にする
  - `csrcs` は `const std::vector<uint32_t>&` を返すので、既存の `webrtc_uint32_vector` の借用として返す
  - `receive_time` は `webrtc::Timestamp`、`local_capture_clock_offset` は `webrtc::TimeDelta` なので、RULES に従い int64 マイクロ秒で扱う
  - `audio_level` は `std::optional<uint8_t>` なので、RULES の optional 則で扱う
  - `absolute_capture_time` は `std::optional<webrtc::AbsoluteCaptureTime>` なので、RULES の optional 則で扱う
- `webrtc_c/api/rtp_packet_infos.h` に `webrtc_RtpPacketInfos` を追加する
  - `WEBRTC_DECLARE_VECTOR(webrtc_RtpPacketInfo)` でベクタを追加する
  - `webrtc_RtpPacketInfos_new(const struct webrtc_RtpPacketInfo_vector* entries)`、デストラクタ、`size` / `empty` / `get` (借用した `const struct webrtc_RtpPacketInfo*` を返す) を追加する
- `webrtc_c/api/rtp_headers.h` に `webrtc_AbsoluteCaptureTime` を追加する
  - `absolute_capture_timestamp` と `estimated_capture_clock_offset` の getter / setter
- Rust 側
  - `RtpPacketInfo` / `RtpPacketInfoRef<'a>` / `AbsoluteCaptureTime`
  - `RtpPacketInfos` / `RtpPacketInfosRef<'a>`
  - `RtpPacketInfo::new()` と setter でパケット情報を組み立てられるようにする
  - `RtpPacketInfos::new(entries: Vec<RtpPacketInfo>)` を用意する
- `CHANGES.md` の `## develop` に `[ADD]` を記載する

## 完了条件

- C API と Rust API で `RtpPacketInfo` の全フィールドを読み書きできる
- `RtpPacketInfos` を空で作れる
- `RtpPacketInfo` のベクタから `RtpPacketInfos` を作れる
- `RtpPacketInfos` の `size` / `empty` / `get` が使える
- `AbsoluteCaptureTime` の値を getter / setter で往復できる
- `src/tests.rs` に、`RtpPacketInfo` の各フィールドの往復、`RtpPacketInfos` の件数と要素の取得、`AbsoluteCaptureTime` の往復を確認するテストを追加する
- `cargo test --workspace --features source-build`、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`python3 webrtc/run.py format --check` が成功する
- `CHANGES.md` の `## develop` に `[ADD]` が記載されている

## 解決方法

- webrtc_c に `webrtc_RtpPacketInfo` / `webrtc_RtpPacketInfos` / `webrtc_AbsoluteCaptureTime` を追加した
  - `webrtc_RtpPacketInfo` は生成・破棄と各フィールドの getter / setter を持ち、`csrcs` は `webrtc_uint32_vector` の借用を返す
  - `webrtc_RtpPacketInfos` は `webrtc_RtpPacketInfo_vector` から生成でき、`size` / `empty` / `get` を持つ
  - `webrtc_AbsoluteCaptureTime` は `absolute_capture_timestamp` と `estimated_capture_clock_offset` の getter / setter を持つ
- Rust に `RtpPacketInfo` / `RtpPacketInfoRef` / `AbsoluteCaptureTime` / `RtpPacketInfos` / `RtpPacketInfosRef` を追加した
  - `RtpPacketInfo::new()` と setter でパケット情報を組み立て、getter で読み出せる
  - `RtpPacketInfos::new(entries: Vec<RtpPacketInfo>)` で生成し、`len` / `is_empty` / `get` で要素を取得できる
- `src/tests.rs` に `RtpPacketInfo` の各フィールドの往復、`RtpPacketInfos` の件数と要素の取得、`AbsoluteCaptureTime` の往復を確認するテストを追加した
- `CHANGES.md` の `## develop` に `[ADD]` を追加した
- `cargo test --workspace --features source-build`、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`python3 webrtc/run.py format --check` が成功した
