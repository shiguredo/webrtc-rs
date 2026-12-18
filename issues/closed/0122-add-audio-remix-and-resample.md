# 音声フレームのミックスとリサンプルを行えるようにする

- Created: 2026-12-17
- Completed: 2026-12-18
- Branch: feature/add-audio-remix-and-resample
- Polished: {YYYY-MM-DD}

## 目的

libwebrtc の `webrtc::voe::RemixAndResample` と `webrtc::PushResampler<int16_t>` は、10 ms の音声フレームを任意のサンプルレート・チャネル数へ変換する。webrtc-rs にはこれらを利用する手段が無く、受信した音声を任意の形式へ変換できない。

## 現状

- `webrtc::AudioFrame` (`api/audio/audio_frame.h`) は 10 ms の int16 PCM を保持し、`data()` / `mutable_data(samples_per_channel, num_channels)` / `samples_per_channel()` / `sample_rate_hz()` / `num_channels()` などのメソッドと、`timestamp_` / `elapsed_time_ms_` / `ntp_time_ms_` などの public フィールドを持つ
- `webrtc::PushResampler<int16_t>` (`common_audio/resampler/include/push_resampler.h`) はサンプルレート変換を行う
- `webrtc::voe::RemixAndResample` (`audio/remix_resample.h`) はチャネル変換とサンプルレート変換をまとめて行う
- webrtc-rs の C ラッパーと Rust API には、いずれも対応する型・関数が無い
- 音声の受信は `AudioTrackSink` でネイティブのサンプルレート・チャネル数のまま受け取る

## 設計方針

`webrtc/RULES.md` に従い、C++ の型と関数を C API に写し、Rust 側にも対応する型と関数を追加する。

- `webrtc_c/api/audio/audio_frame.h` に `webrtc_AudioFrame` を追加する
  - コンストラクタと `data()` / `mutable_data()` / `samples_per_channel()` / `sample_rate_hz()` / `num_channels()`
  - `data()` と `mutable_data()` は `InterleavedView` を返すため、C 側ではポインタと要素数で表現する
  - `timestamp_` / `elapsed_time_ms_` / `ntp_time_ms_` は public フィールドなので、RULES のフィールド則に従い `_get_` / `_set_` を追加する
- `webrtc_c/common_audio/resampler/include/push_resampler.h` に `webrtc_PushResamplerInt16` を追加する
  - `webrtc::PushResampler<int16_t>` のインスタンスを保持する型とする
  - コンストラクタと `Resample` を公開する
  - `InterleavedView` は非所有ビューなので、C 側ではポインタと要素数で表現し、C++ 側で `InterleavedView` を構築する
- `webrtc_c/audio/remix_resample.h` に `webrtc::voe::RemixAndResample` の 2 つのオーバーロードを追加する
- テンプレートのインスタンス名 (`webrtc_PushResamplerInt16`) が RULES の命名則に沿っているか、実装時に対応する C++ の宣言と突き合わせて確認する
- Rust 側
  - `AudioFrame` を追加する
    - コンストラクタ、`data()` / `mutable_data()`、`samples_per_channel()` / `sample_rate_hz()` / `num_channels()`
    - `timestamp` / `elapsed_time_ms` / `ntp_time_ms` の getter / setter
  - `PushResamplerInt16` を追加する
    - コンストラクタと `resample()`
  - `remix_and_resample()` を追加する
    - C++ の 2 つのオーバーロードに対応する
- `CHANGES.md` の `## develop` に `[ADD]` を記載する

## 完了条件

- C API と Rust API の両方で、48 kHz ステレオの 10 ms int16 フレームを 16 kHz モノラルの `AudioFrame` へ変換できる
- `src/tests.rs` で、変換後のフレームが 160 サンプル・1 チャネル・16 kHz になることを確認する
- 同じサンプルレート・チャネル数を指定した場合に、サンプル数とチャネル数が変わらないことを確認する
- 無音の入力を変換した場合に、出力がすべて 0 になることを確認する
- `cargo test --workspace --features source-build`、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`python3 webrtc/run.py format --check` が成功する
- `CHANGES.md` の `## develop` に `[ADD]` が記載されている

## 解決方法

- webrtc_c に `webrtc_AudioFrame` / `webrtc_PushResamplerInt16` / `webrtc_voe_RemixAndResample` / `webrtc_voe_RemixAndResampleWithInterleavedView` を追加した
- `webrtc_AudioFrame` に生成・破棄、`data()` / `data_view()` / `mutable_data()` / `mutable_data(samples_per_channel, num_channels)`、`samples_per_channel()` / `sample_rate_hz()` / `num_channels()`、`timestamp_` / `elapsed_time_ms_` / `ntp_time_ms_` の getter / setter を追加した
- `data()` はポインタを返し、`InterleavedView` を返すのは `data_view()` と `mutable_data(samples_per_channel, num_channels)` なので、それぞれ C++ の宣言に合わせて写した。`InterleavedView` を返す関数は RULES に従い `out_data` / `out_size` の out パラメータで返す
- `webrtc_AudioFrame` に `Mute()` / `muted()` / `CopyFrom()` を追加した
- Rust に `AudioFrame` / `PushResamplerInt16` / `remix_and_resample` / `remix_and_resample_with_interleaved_view` を追加した。`AudioFrame` は `mute` / `muted` / `copy_from` と `Clone` を持つ
- `src/tests.rs` に 48 kHz ステレオから 16 kHz モノラルへの変換、同一形式の維持、無音の維持、`PushResamplerInt16` 単体、ミュート、複製のテストを追加した
- `CHANGES.md` の `## develop` に `[ADD]` を追加した
- `cargo test --workspace --features source-build` は 179 件成功し、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`python3 webrtc/run.py format --check` も成功した
