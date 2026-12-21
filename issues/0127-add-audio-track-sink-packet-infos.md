# 音声の受信コールバックで RtpPacketInfos を取得できるようにする

- Created: 2026-12-17
- Completed: 2026-12-21
- Branch: feature/add-audio-track-sink-packet-infos
- Polished: {YYYY-MM-DD}

## 目的

libwebrtc の `webrtc::AudioTrackSinkInterface::OnData` には 5 引数・6 引数・7 引数のオーバーロードがある。

- 受信音声の経路 (`pc/remote_audio_source.cc` の `RemoteAudioSource::OnData`) は 7 引数版を呼び、`absolute_capture_timestamp_ms` には `std::nullopt` を、`RtpPacketInfos` には受信したパケットの情報を渡す
- 無音注入の経路 (`pc/encoded_audio_frame_injector.cc` の `InjectSilenceInternal`) は 6 引数版を `TimeMillis()` 付きで呼ぶ
- 5 引数版を直接呼ぶ箇所は無い (`pc/rtp_sender.h` の `LocalAudioSinkAdapter` は 5 引数版を 6 引数版へ委譲する実装を持つ)
- 5 引数版は deprecated で、7 引数版を実装するよう libwebrtc のヘッダに書かれている

webrtc-rs の C ラッパーは 5 引数版だけを cbs に公開しているため、受信音声の `RtpPacketInfos` を取得できない。C API と Rust API を 7 引数版に合わせる。

## 前提条件

`RtpPacketInfos` / `RtpPacketInfo` / `AbsoluteCaptureTime` が C API と Rust API に公開されていること。先に `0126-add-rtp-packet-info.md` の対応が入っていること。

## 現状

- `webrtc/src/webrtc_c/api/media_stream_interface.h` の `webrtc_AudioTrackSinkInterface_cbs::OnData` は `audio_data` / `bits_per_sample` / `sample_rate` / `number_of_channels` / `number_of_frames` の 5 引数
- `AudioTrackSinkInterfaceImpl` は 5 引数版だけを override している
- Rust の `AudioTrackSinkHandler::on_data` も 5 引数
- `src/api/audio.rs` の `AudioTrackSink` が cbs を組み立てている
- sink へデータを流す `webrtc_AudioTrackSinkInterface_OnData` が無い
- Rust に sink の非所有ハンドルが無い
- m160 の非テストコードで `AudioTrackSinkInterface::OnData` を直接呼ぶのは `RemoteAudioSource` (7 引数版) と `EncodedAudioFrameInjector` (6 引数版) の 2 箇所だけ

## 設計方針

`webrtc/RULES.md` に従い、C++ の `AudioTrackSinkInterface::OnData` のシグネチャを C API に写し、Rust 側のハンドラにも同じ値を受け取る口を追加する。

- cbs の `OnData` を 7 引数版に合わせる
  - `audio_data` / `bits_per_sample` / `sample_rate` / `number_of_channels` / `number_of_frames`
  - `int has_absolute_capture_timestamp_ms` と `int64_t absolute_capture_timestamp_ms` (RULES の optional 則に従い、`has` が 0 のときは値を読まない)
  - `const struct webrtc_RtpPacketInfos* packet_infos` (C++ 側の `const RtpPacketInfos&` に対応する)
- `AudioTrackSinkInterfaceImpl` は 7 引数版だけを override し、受け取った引数をそのまま cbs へ渡す
  - 6 引数版と 5 引数版は override しない。基底の 6 引数版は 5 引数版へ委譲する実装であり、C ラッパー側で挙動を変えない
  - 6 引数版を呼ぶ `EncodedAudioFrameInjector` の経路は、C ラッパーからは利用できないため対象外とする
- sink へデータを流す `webrtc_AudioTrackSinkInterface_OnData` を追加する
  - 引数は cbs と同じ
- Rust 側
  - `AudioTrackSinkPtr` を追加する
    - C++ 側が所有する `webrtc_AudioTrackSinkInterface` を非所有で保持する Send なハンドルとする (`AudioTransportPtr` と同じ形)
    - `on_data(...)` で `webrtc_AudioTrackSinkInterface_OnData` を呼ぶ
  - `AudioTrackSinkHandler::on_data` に `absolute_capture_timestamp_ms: Option<i64>` と `packet_infos: RtpPacketInfosRef<'_>` を追加する
  - `AudioTrackSink` の cbs 実装で、`has` 付きの値と借用した `RtpPacketInfos` を変換する
- 既存の `AudioTrackSink` の実装とテストを新しい cbs に合わせて更新する
- cbs のシグネチャが変わるため、`CHANGES.md` の `## develop` に `[CHANGE]` を記載する

### 6 引数版を実装しない理由

- 7 引数版は、2026-09-17 の upstream コミット (Propagate RtpPacketInfos to audio OnData sink callbacks) で「後方互換のための既定実装付き」で追加された新しい実装先であり、5 引数版は deprecated と明記されている
- 6 引数版は deprecated ではないが、直接呼ぶのは `EncodedAudioFrameInjector` だけであり、この経路は C ラッパーから利用できない
- 6 引数版と 7 引数版の両方を実装する案も検討したが、6 引数版が将来無くなったときに 7 引数版側のコールバック名だけが残って名前が実態と合わなくなるため採用しない
- 将来 libwebrtc が C ラッパーから到達できる 6 引数版の呼び出しを追加した場合は、その時点で別途対応する

## 完了条件

- cbs と Rust のハンドラで `absolute_capture_timestamp_ms` と `RtpPacketInfos` を取得できる
- `AudioTrackSinkPtr::on_data` で sink へデータを流せる
- `src/tests.rs` に、`AudioTrackSink` と `AudioTrackSinkPtr` を作り、`on_data` を直接呼ぶテストを追加する
  - タイムスタンプを指定した場合に同じ値が観測される
  - `RtpPacketInfos` を指定した場合に同じ値が観測される
  - 空の `RtpPacketInfos` を指定した場合に空として観測される
  - タイムスタンプを指定しない場合に `None` として観測される
- `cargo test --workspace --features source-build`、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`python3 webrtc/run.py format --check` が成功する
- `CHANGES.md` の `## develop` に `[CHANGE]` が記載されている

## 解決方法

- webrtc_c の `webrtc_AudioTrackSinkInterface_cbs::OnData` を 7 引数版に変更し、`has_absolute_capture_timestamp_ms` / `absolute_capture_timestamp_ms` / `packet_infos` を受け取るようにした
  - `AudioTrackSinkInterfaceImpl` は 7 引数版の `OnData` だけを override し、optional の変換に `webrtc_c::OptionalGet` と `webrtc_c::OptionalSet` を使用した
  - sink へデータを流す `webrtc_AudioTrackSinkInterface_OnData` を追加した
- Rust の `AudioTrackSinkHandler::on_data` に `absolute_capture_timestamp_ms: Option<i64>` と `packet_infos: RtpPacketInfosRef<'_>` を追加した
  - cbs の trampoline で `has` 付きの値と借用した `RtpPacketInfos` を変換する
- 非所有ハンドル `AudioTrackSinkPtr` を追加し、`on_data` で sink へデータを流せるようにした
- `src/tests.rs` に、`AudioTrackSink` と `AudioTrackSinkPtr` を作り、`on_data` を直接呼んでタイムスタンプと `RtpPacketInfos` を確認するテストを追加した
- `CHANGES.md` の `## develop` に `[CHANGE]` を追加した
- `cargo test --workspace --features source-build`、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`python3 webrtc/run.py format --check` が成功した
