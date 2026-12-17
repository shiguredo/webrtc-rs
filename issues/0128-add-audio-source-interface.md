# 独自の AudioSourceInterface を実装できるようにする

- Created: 2026-12-17
- Completed: {YYYY-MM-DD}
- Branch: feature/add-audio-source-interface
- Polished: {YYYY-MM-DD}

## 目的

libwebrtc の `webrtc::AudioSourceInterface` は、利用側が実装して音声データを供給するためのインターフェースである。`AudioTrack` は `AudioRtpSender` から sink を登録し、登録された sink へ 10 ms ずつ PCM を流すことで音声が送信される。

webrtc-rs は `webrtc_AudioSourceInterface` を参照カウント型として宣言するだけで、メソッドを公開していない。そのため利用側が独自の音声ソースを実装できず、音声入力を差し替える手段が `AudioDeviceModule` の実装だけになっている。`AudioDeviceModule` は `PeerConnectionFactory` に対して 1 つしか設定できないため、複数の音声トラックへ別々のデータを供給できない。

`webrtc::AudioSourceInterface` を実装するための cbs と、Rust 側のトレイトとコンストラクタを追加し、トラックごとに独立した音声ソースを利用できるようにする。

## 前提条件

登録された sink へデータを流す `webrtc_AudioTrackSinkInterface_OnData` と Rust の `AudioTrackSinkPtr` は `0127-add-audio-track-sink-packet-infos.md` で追加する。先に 0127 の対応が入っていること。

## 現状

- `webrtc/src/webrtc_c/api/media_stream_interface.h` は `WEBRTC_DECLARE_REFCOUNTED(webrtc_AudioSourceInterface)` だけを宣言しており、`state` / `remote` / `SetVolume` / `RegisterAudioObserver` / `UnregisterAudioObserver` / `AddSink` / `RemoveSink` を公開していない
- 同じファイルの `webrtc_AudioTrackSinkInterface` は cbs と `webrtc_AudioTrackSinkInterface_new` を公開しており、利用側が実装するインターフェースを cbs で受けるパターンが既にある
- `webrtc_AudioTrackSinkInterface` には `OnData` を呼び出す関数が無い。cbs の `AddSink` で受け取った sink を保持しても、C 側からデータを流せない (この関数は 0127 で追加する)
- Rust 側の `AudioTrackSource` は `webrtc_AudioSourceInterface_refcounted` のラッパーで、ハンドラから生成するコンストラクタが無い
- `src/helper/handler.rs` の `HandlerState` / `create_with_handler` / `destroy_handler` が、cbs で実装する既存の型 (`AudioTrackSink` / `VideoSink` など) で使われている

## 設計方針

`webrtc/RULES.md` に従い、`api/media_stream_interface.h` の C++ API をそのまま写す。

- `webrtc_c/api/media_stream_interface.h` に `webrtc_AudioSourceInterface_cbs` を追加する
  - `State` / `Remote` / `AddSink` / `RemoveSink` / `OnDestroy` を持つ
  - `SetVolume` / `RegisterAudioObserver` / `UnregisterAudioObserver` は C++ の既定実装 (no-op) をそのまま使う。`AudioObserver` 型の公開が別途必要になるため本 issue の対象外とする
  - `RegisterObserver` / `UnregisterObserver` も `webrtc::Notifier<webrtc::AudioSourceInterface>` を基底クラスにして C++ 側で処理し、cbs には出さない
  - cbs の関数ポインタは null 非許容とし、構築時に `assert` で契約違反を検出する
- `webrtc_AudioSourceInterface_new(const struct webrtc_AudioSourceInterface_cbs* cbs, void* user_data)` を追加し、`struct webrtc_AudioSourceInterface_refcounted*` を返す
- `webrtc_MediaSourceInterface_SourceState` の定数 (`kInitializing` / `kLive` / `kEnded` / `kMuted`) を追加する。`State` はこの値を受け取る
- `state` / `remote` は C++ 側が const メソッドなので、対応する cbs は const ポインタを受け取る (RULES の const 性)
- `state` / `remote` の読み出し用に `webrtc_AudioSourceInterface_state` / `webrtc_AudioSourceInterface_remote` を追加する (C++ の const メソッドに対応)
- sink への送出には 0127 で追加する `webrtc_AudioTrackSinkInterface_OnData` を使う
- Rust 側
  - `AudioSourceInterfaceHandler` トレイトと `AudioTrackSource::new_with_handler(handler: Box<dyn AudioSourceInterfaceHandler>)` を追加する
  - トレイトの境界は `Send + Sync` とし、メソッドは `&self` で受ける
    - `AddSink` / `RemoveSink` は signaling thread から、`state` / `remote` は任意のスレッドから呼ばれるため、実装側が内部可変性で同期する形にする
  - メソッドは `state` / `remote` / `add_sink` / `remove_sink` とする
    - `state` は既定実装で `MediaSourceState::Live` を返す
    - `remote` は既定実装で `false` を返す
    - `add_sink` / `remove_sink` は必須とする
  - `webrtc::MediaSourceInterface::SourceState` に対応する `MediaSourceState` (`Initializing` / `Live` / `Ended` / `Muted`) を追加する
  - `AudioTrackSource` に `state()` / `remote()` を追加する
  - ハンドラへ渡す sink は 0127 で追加する `AudioTrackSinkPtr` とする。既存の `AudioTrackSink` は Drop で `webrtc_AudioTrackSinkInterface_delete` を呼ぶ所有型なので流用しない
  - `AudioTrackSinkPtr::on_data` で PCM を送出できるようにする
  - 生成した `AudioTrackSource` は既存の `PeerConnectionFactory::create_audio_track` にそのまま渡せること
- `CHANGES.md` の `## develop` に `[ADD]` を記載する

## 完了条件

- C API に `webrtc_AudioSourceInterface_cbs` / `webrtc_AudioSourceInterface_new` が追加され、cbs で独自ソースを生成できる
- `webrtc_MediaSourceInterface_SourceState` の定数が追加され、`AudioTrackSource::state()` / `remote()` が cbs の戻り値を Rust の `MediaSourceState` / `bool` として返す
- `AudioTrack::add_sink` / `remove_sink` が cbs の `AddSink` / `RemoveSink` に通知される
- Rust API で独自音声ソースを生成でき、`AudioTrackSinkPtr::on_data` で登録された sink へ 10 ms 単位の int16 PCM を送出できる
- `AudioSourceInterfaceHandler` の既定実装で、`state` が `MediaSourceState::Live`、`remote` が `false` になることを確認する
- 同一 factory で作成した複数の音声トラックに対し、それぞれ独立したソースからデータを送出できる。一方の sink にだけデータが届くことをテストで確認する
- `src/tests.rs` に、独自ソースから送出したデータが `AudioTrack` に登録した `AudioTrackSink` のハンドラで受信されるテストを追加する
- 同じテストで、sink を登録していない状態と `remove_sink` の後ではハンドラが呼ばれないことを確認する
- `cargo test --workspace --features source-build`、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`python3 webrtc/run.py format --check` が成功する
- `CHANGES.md` の `## develop` に `[ADD]` が記載されている
