# TransformableAudioFrameInterface を利用できるようにする

- Created: 2026-12-17
- Completed: 2026-12-19
- Branch: feature/add-transformable-audio-frame
- Polished: {YYYY-MM-DD}

## 目的

音声のエンコード済みフレームは `webrtc::TransformableAudioFrameInterface` (`api/frame_transformer_interface.h`) で音声固有の情報を持つ。webrtc-rs の C ラッパーは `webrtc_TransformableFrameInterface` と `webrtc_TransformableVideoFrameInterface` だけを公開しているため、`FrameTransformer` のハンドラで音声フレームを受け取っても音声固有の情報を取得・設定できない。

## 現状

- `webrtc/src/webrtc_c/api/frame_transformer_interface.h` は `webrtc_TransformableFrameInterface` と `webrtc_TransformableVideoFrameInterface` を公開している
- C++ の `TransformableAudioFrameInterface` は `GetContributingSources` / `SequenceNumber` / `AbsoluteCaptureTimestamp` / `Type` / `AudioLevel` / `CanSetAudioLevel` / `SetAudioLevel` を持つ
- Rust 側には `TransformableFrame` と `TransformableVideoFrame` があるが、音声用の型が無い

## 設計方針

`webrtc/RULES.md` に従い、既存の `TransformableVideoFrameInterface` と同じ形で C API に写し、Rust 側にも対応する型を追加する。

- `webrtc_c/api/frame_transformer_interface.h` に `webrtc_TransformableAudioFrameInterface` を追加する
  - C++ と同じ getter / setter を公開する
  - `FrameType` は C++ の enum を定数として公開する
  - `webrtc_TransformableFrameInterface_cast_to_webrtc_TransformableAudioFrameInterface` と const 版を追加する
- Rust 側
  - `TransformableAudioFrame` を追加する
    - `contributing_sources` / `sequence_number` / `absolute_capture_timestamp` / `frame_type` / `audio_level` の getter
    - `set_audio_level()`
  - `TransformableFrame::cast_to_audio_frame()` / `cast_to_audio_frame_mut()` を追加する
  - `AudioFrameType` を追加する
- `CHANGES.md` の `## develop` に `[ADD]` を記載する

## 完了条件

- C API と Rust API で音声フレームへダウンキャストでき、全 getter が使える
- `CanSetAudioLevel` が true のフレームで `SetAudioLevel` が使える
- `src/tests.rs` に、ローカルの 2 つの `PeerConnection` を接続し、音声トラックに `FrameTransformer` を設定して、送信側と受信側のハンドラで音声フレームを受け取るテストを追加する
  - 受信したフレームを音声フレームへダウンキャストできること
  - `SSRC` / `contributing_sources` / `sequence_number` / `audio_level` が取得できること
- `cargo test --workspace --features source-build`、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`python3 webrtc/run.py format --check` が成功する
- `CHANGES.md` の `## develop` に `[ADD]` が記載されている

## 解決方法

- webrtc_c に `webrtc_TransformableAudioFrameInterface` を追加し、`GetContributingSources` / `SequenceNumber` / `AbsoluteCaptureTimestamp` / `Type` / `AudioLevel` / `CanSetAudioLevel` / `SetAudioLevel` と const / 非 const のキャスト関数、`FrameType` の typedef と定数を公開した
- Rust に `TransformableAudioFrame` と `TransformableAudioFrameType` を追加し、`TransformableFrame` から `TryFrom` でダウンキャストできるようにした
- `TransformableFrameDirection` を `TransformableFrameInterface::Direction` の定数と比較して変換するようにし、`Unknown` と `Other(i32)` に分けた
- `src/tests.rs` に 2 つの `PeerConnection` を接続し、送信側と受信側のハンドラで音声フレームを受け取るテストを追加した
- `CHANGES.md` の `## develop` に `[ADD]` と `[CHANGE]` を追加した
