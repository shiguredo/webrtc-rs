# VoiceActivityDetectorWrapper を利用できるようにする

- Created: 2026-12-17
- Completed: 2026-12-19
- Branch: feature/add-voice-activity-detector
- Polished: {YYYY-MM-DD}

## 目的

libwebrtc の `webrtc::VoiceActivityDetectorWrapper` (`modules/audio_processing/agc2/vad_wrapper.h`) は、10 ms の音声フレームから音声確率を返す VAD である。webrtc-rs では利用できず、音声区間の判定をアプリケーションから行えない。

## 現状

- `webrtc::VoiceActivityDetectorWrapper` は `webrtc::AvailableCpuFeatures` (`modules/audio_processing/agc2/cpu_features.h`) とサンプルレートを指定して生成し、`Analyze(DeinterleavedView<const float>)` で確率を得る
- `webrtc::AvailableCpuFeatures` は `sse2` / `avx2` / `neon` のフラグを持ち、`webrtc::GetAvailableCpuFeatures()` と `webrtc::NoAvailableCpuFeatures()` で取得できる
- webrtc-rs の C ラッパーと Rust API には、VAD と CPU 機能フラグのどちらも無い

## 設計方針

`webrtc/RULES.md` に従い、C++ の型と関数を C API に写し、Rust 側にも対応する型を追加する。

- `webrtc_c/modules/audio_processing/agc2/cpu_features.h` に `webrtc_AvailableCpuFeatures` を追加する
  - `sse2` / `avx2` / `neon` の getter
  - `webrtc_GetAvailableCpuFeatures()` / `webrtc_NoAvailableCpuFeatures()`
- `webrtc_c/modules/audio_processing/agc2/vad_wrapper.h` に `webrtc_VoiceActivityDetectorWrapper` を追加する
  - デフォルトの VAD を使う 2 つのコンストラクタ (CPU 機能とサンプルレートを受け取るもの、リセット周期も受け取るもの) と `Analyze`、デストラクタ
  - `MonoVad` を差し替えるコンストラクタは本 issue の対象外とする
  - `Analyze` の `DeinterleavedView<const float>` は、C 側ではチャネルごとのポインタ配列とサンプル数で表現する
- Rust 側
  - `AvailableCpuFeatures` を追加する
    - `sse2` / `avx2` / `neon` の getter
    - `get_available_cpu_features()` / `no_available_cpu_features()`
  - `VoiceActivityDetectorWrapper` を追加する
    - デフォルトの VAD を使う 2 つのコンストラクタと `analyze()`
- `CHANGES.md` の `## develop` に `[ADD]` を記載する

## 完了条件

- CPU 機能フラグを取得でき、明示的に指定して VAD を生成できる
- Rust API で 24 kHz の 10 ms モノラル float フレームを渡すと、0.0 以上 1.0 以下の確率が返る
- `src/tests.rs` で、無音のフレームより音声的なフレーム (正弦波) の方が確率が高いことを確認する
- 8 kHz / 16 kHz / 48 kHz の 10 ms フレームでも生成と解析ができることを確認する
- `cargo test --workspace --features source-build`、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`python3 webrtc/run.py format --check` が成功する
- `CHANGES.md` の `## develop` に `[ADD]` が記載されている

## 解決方法

- webrtc_c に `webrtc_AvailableCpuFeatures` と `webrtc_VoiceActivityDetectorWrapper` を追加した
- Rust に `AvailableCpuFeatures`、`get_available_cpu_features()`、`no_available_cpu_features()`、`VoiceActivityDetectorWrapper` を追加した
- `src/tests.rs` に無音と正弦波の音声確率の比較、8 kHz / 16 kHz / 48 kHz での生成と解析、リセット周期の指定、CPU 機能フラグの取得のテストを追加した
- `CHANGES.md` の `## develop` に `[ADD]` を追加し、README の対応 API に追記した
