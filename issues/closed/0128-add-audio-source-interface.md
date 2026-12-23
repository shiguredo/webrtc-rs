# 独自の AudioSourceInterface を実装できるようにする

- Created: 2026-12-17
- Completed: 2026-12-23
- Branch: feature/add-audio-source-interface
- Polished: {YYYY-MM-DD}

## 目的

libwebrtc の `webrtc::AudioSourceInterface` は、利用側が実装して音声データを供給するためのインターフェースである。`AudioTrack` は `AudioRtpSender` から sink を登録し、登録された sink へ 10 ms ずつ PCM を流すことで音声が送信される。

webrtc-rs は `webrtc_AudioSourceInterface` を参照カウント型として宣言するだけで、メソッドを公開していない。そのため利用側が独自の音声ソースを実装できず、音声入力を差し替える手段が `AudioDeviceModule` の実装だけになっている。`AudioDeviceModule` は `PeerConnectionFactory` に対して 1 つしか設定できないため、複数の音声トラックへ別々のデータを供給できない。

`webrtc::AudioSourceInterface` を実装するための cbs と、Rust 側のトレイトとコンストラクタを追加し、トラックごとに独立した音声ソースを利用できるようにする。

音声データを sink へ流す処理は利用者側の handler 実装が行う。webrtc-rs は sink 一覧の管理、音声データ送出用の API、専用スレッドを提供しない。

## 前提条件

- `webrtc_AudioTrackSinkInterface_OnData` と Rust の `AudioTrackSinkPtr` が `0127-add-audio-track-sink-packet-infos.md` で追加済みであること
- 1 つの `AudioTrackSource` は 1 つの `PeerConnectionFactory` に紐付ける。同じ source を複数の factory や複数の signaling thread で共有しない
- source の生成に使った `PeerConnectionFactory` と、その生成に使った signaling thread / network thread は、source とそこから作った `AudioTrack`、登録した sink をすべて破棄するまで停止させない
- `AudioTrack::add_sink` / `remove_sink` の登録期間の寿命問題は `0104-bug-safe-api-use-after-free.md` の #9 で扱う。本 issue では `AudioTrack::add_sink` / `remove_sink` の API と実装を変更しない
- `AudioTrackSinkHandler` の `Send + Sync` 化は `0107-bug-safe-api-data-race.md` で扱う。本 issue では handler の排他により同じ sink への `on_data` を直列化する

## 現状

- `webrtc/src/webrtc_c/api/media_stream_interface.h` は `WEBRTC_DECLARE_REFCOUNTED(webrtc_AudioSourceInterface)` だけを宣言しており、`state` / `remote` / `SetVolume` / `RegisterAudioObserver` / `UnregisterAudioObserver` / `AddSink` / `RemoveSink` を公開していない
- 同じファイルの `webrtc_AudioTrackSinkInterface` は cbs と `webrtc_AudioTrackSinkInterface_new` を公開しており、利用側が実装するインターフェースを cbs で受けるパターンが既にある
- `webrtc_AudioTrackSinkInterface` には `OnData` を呼び出す関数が無い。cbs の `AddSink` で受け取った sink を保持しても、C 側からデータを流せない (この関数は 0127 で追加済み)
- Rust 側の `AudioTrackSource` は `webrtc_AudioSourceInterface_refcounted` のラッパーで、ハンドラから生成するコンストラクタが無い
- `src/helper/handler.rs` の `HandlerState` / `create_with_handler` / `destroy_handler` が、cbs で実装する既存の型 (`AudioTrackSink` / `VideoSink` など) で使われている
- `AudioTrackSinkPtr` にはポインタ同一性を比較する `PartialEq` / `Eq` が無く、ハンドラが `remove_sink` で受け取った sink を一覧から特定できない
- `AudioTrackSinkPtr::from_raw` には `#[cfg_attr(not(test), expect(dead_code))]` が付いており、非テストコードから使うと clippy の expectation が未充足になる
- `AudioTrack::add_sink` は `&AudioTrackSink` を受け取り、`AudioTrack::remove_sink` を呼ぶまで sink を生存させる契約が Rustdoc にだけ書かれている。登録中の `AudioTrackSink` の所有者は利用者のままで、登録解除より先に drop すると use-after-free になる
- `RemoteAudioSource` は `sink_lock_` を `AddSink` / `RemoveSink` / `OnData` で共有し、`RemoveSink` が実行中の `OnData` の完了を待つ。`LocalAudioSource` の `AddSink` / `RemoveSink` は no-op である

## 設計方針

`webrtc/RULES.md` に従い、C++ ラッパーには sink 一覧や排他機構を持たせず、`api/media_stream_interface.h` の C++ API を cbs へ写す。

### C++ 側

- `AudioSourceInterfaceImpl` は `webrtc::Notifier<webrtc::AudioSourceInterface>` を基底クラスにして `AudioSourceInterface` を実装する
  - `state` / `remote` は cbs の `State` / `Remote` を呼ぶ
  - `AddSink` / `RemoveSink` は cbs の `AddSink` / `RemoveSink` を呼ぶだけにする。C++ 側で sink 一覧を持たず、ロックも取らない
  - `SetVolume` / `RegisterAudioObserver` / `UnregisterAudioObserver` は C++ の既定実装 (no-op) をそのまま使う。`AudioObserver` 型の公開が別途必要になるため本 issue の対象外とする
  - `RegisterObserver` / `UnregisterObserver` は `webrtc::Notifier` が処理し、cbs には出さない
  - `options()` は既定実装が返す空の `AudioOptions` をそのまま使う。独自ソースから設定する API は本 issue の対象外とする
- `webrtc_c/api/media_stream_interface.h` に `webrtc_AudioSourceInterface_cbs` を追加する
  - `State` / `Remote` / `AddSink` / `RemoveSink` / `OnDestroy` を持つ
  - cbs の関数は `self` を受け取らないため、`State` / `Remote` は `void* user_data` のみを受け取り、`AddSink` / `RemoveSink` は `struct webrtc_AudioTrackSinkInterface*` と `void* user_data` を受け取る
  - `State` の戻り値は `webrtc_MediaSourceInterface_SourceState`、`Remote` の戻り値は `int` とする
  - cbs の関数ポインタは null 非許容とし、構築時に `assert` で契約違反を検出する
- `webrtc_AudioSourceInterface_cbs` のシグネチャは次のとおりとする
  - `webrtc_MediaSourceInterface_SourceState (*State)(void* user_data)`
  - `int (*Remote)(void* user_data)`
  - `void (*AddSink)(struct webrtc_AudioTrackSinkInterface* sink, void* user_data)`
  - `void (*RemoveSink)(struct webrtc_AudioTrackSinkInterface* sink, void* user_data)`
  - `void (*OnDestroy)(void* user_data)`
- `webrtc_AudioSourceInterface_new(const struct webrtc_AudioSourceInterface_cbs* cbs, void* user_data)` を追加し、`struct webrtc_AudioSourceInterface_refcounted*` を返す
- `webrtc_MediaSourceInterface_SourceState` の typedef (`int`) と定数 (`kInitializing` / `kLive` / `kEnded` / `kMuted`) を追加する
- `webrtc_AudioSourceInterface_state` / `webrtc_AudioSourceInterface_remote` を追加する。C++ 側の const メソッドに対応するため、`self` は `const struct webrtc_AudioSourceInterface*` とする
- sink への送出には 0127 で追加済みの `webrtc_AudioTrackSinkInterface_OnData` を使う

### Rust 側

- `AudioTrackSourceHandler` トレイトと `AudioTrackSource::new_with_handler(handler: Box<dyn AudioTrackSourceHandler>)` を追加する
  - トレイトの境界は `Send + Sync` とする
  - メソッドは `state` / `remote` / `add_sink` / `remove_sink` とし、すべて `&self` で受ける
  - `state` は既定実装で `MediaSourceState::Live` を返す
  - `remote` は既定実装で `false` を返す
  - `add_sink` / `remove_sink` は必須とする
- `webrtc::MediaSourceInterface::SourceState` に対応する `MediaSourceState` を追加する
  - variant は `Initializing` / `Live` / `Ended` / `Muted` / `Unknown(i32)` とする
- `AudioTrackSource` に `state()` / `remote()` を追加する
- cbs の trampoline は `&HandlerState` の共有参照でハンドラを呼ぶ。ハンドラは `Send + Sync` なので `&mut` は作らない
- `AudioTrackSource` ラッパーは sink 一覧を持たず、`webrtc_AudioSourceInterface_cbs` をハンドラへ転送するだけにする
- ハンドラへ渡す sink は 0127 で追加済みの `AudioTrackSinkPtr` とする。既存の `AudioTrackSink` は Drop で `webrtc_AudioTrackSinkInterface_delete` を呼ぶ所有型なので流用しない
- `AudioTrackSourceHandler` の実装契約
  - `add_sink` / `remove_sink` は signaling thread から呼ばれる
  - `state` / `remote` は signaling thread のほか、Rust の `AudioTrackSource::state()` / `remote()` を呼んだスレッドからも呼ばれ得る
  - ハンドラは sink 一覧を自身で管理する。`AudioTrackSinkPtr` は `AddSink` から `RemoveSink` の間だけ有効な非所有ポインタである
  - `remove_sink` は、その sink への新しい `on_data` を開始せず、呼び出し開始時に実行中だったその sink への `on_data` がすべて完了するまで返してはならない。sink の所有者は `RemoveSink` が返った後に sink を破棄するためである
  - ハンドラは sink 一覧の更新と `on_data` の呼び出しを同じロックなどで排他し、この契約を満たす。`RemoteAudioSource` の `sink_lock_` と同じ構造にする
  - 同じ sink への `on_data` は同時に呼んではならない。0127 の `AudioTrackSinkHandler` は `Send` と `&mut self` であり、上記の排他を `on_data` の呼び出し中にも保持することで直列化する
  - `AudioTrackSinkPtr::on_data` は `unsafe fn` である。ハンドラは、登録済みの sink にだけ呼び、登録解除後は呼ばないこと
  - ある sink の `on_data` コールバック内から、その sink の `AudioTrack::remove_sink` を呼んではならない。`RemoveSink` が実行中の `on_data` の完了を待つため、自己デッドロックする。この禁止事項を `AudioTrackSourceHandler` と `AudioTrack::remove_sink` の Rustdoc に書く
  - 音声データを送る API は webrtc-rs では提供しない。利用者はハンドラの実装と共有した状態 (`Arc` など) に送信メソッドを用意し、そのメソッドから登録済み sink の `AudioTrackSinkPtr::on_data` を直接呼ぶ
- 0127 で追加済みの `AudioTrackSinkPtr` に対する変更
  - ポインタ同一性で比較する `PartialEq` / `Eq` を追加する
  - 0128 の非テストコードから `from_raw` を使うため、`#[cfg_attr(not(test), expect(dead_code))]` を外す
  - 所有者の記述を C++ 側に限定しない内容に更新する
- 動的な state 変更と `Notifier::FireOnChanged` による通知は本 issue の対象外とする
- 生成した `AudioTrackSource` は既存の `PeerConnectionFactory::create_audio_track` にそのまま渡せること
- `AudioTrack::add_sink` / `remove_sink` は変更しない
- `CHANGES.md` の `## develop` に `[ADD]` を記載する

## 完了条件

- C API に `webrtc_AudioSourceInterface_cbs` / `webrtc_AudioSourceInterface_new` が追加され、cbs で独自ソースを生成できる
  - C++ 側の `AudioSourceInterfaceImpl` は sink 一覧やロックを持たず、cbs への転送だけを行う
- `webrtc_MediaSourceInterface_SourceState` の定数が追加され、`AudioTrackSource::state()` / `remote()` が cbs の戻り値を Rust の `MediaSourceState` / `bool` として返す
- `AudioTrackSourceHandler` の既定実装で、`state` が `MediaSourceState::Live`、`remote` が `false` になることを確認する
- `state` が既定値以外 (`Muted`) で `remote()` が `true` を返すハンドラを設定した場合に、cbs の戻り値が `MediaSourceState::Muted` / `true` として観測されることを確認する
- Rust API で独自音声ソースを生成でき、`AudioTrackSinkPtr::on_data` で登録された sink へ 10 ms 単位の int16 PCM を送出できる
- `AudioTrack::add_sink` が cbs の `AddSink` に、`AudioTrack::remove_sink` が cbs の `RemoveSink` に通知されることを確認する
- `AudioTrackSinkPtr` に `PartialEq` / `Eq` が追加され、ハンドラが `remove_sink` で同じ sink を特定できる
- `AudioTrackSourceHandler` と `AudioTrack::remove_sink` の Rustdoc に、`remove_sink` が実行中の `on_data` の完了を待つことと、`on_data` コールバック内から同じ sink の登録解除を呼んではならないことが記載されている
- `src/tests.rs` に、独自ソースから送出したデータが `AudioTrack` に登録した `AudioTrackSink` のハンドラで受信されるテストを追加する
  - sink を登録していない状態と `AudioTrack::remove_sink` の後ではハンドラが呼ばれないことを確認する
- 1 つの独自ソースに 2 つの sink を登録し、片方だけ `AudioTrack::remove_sink` した後は残った sink にだけデータが届くことをテストで確認する
- `on_data` の実行中に別スレッドから `AudioTrack::remove_sink` を呼び、`remove_sink` が実行中の `on_data` の完了まで返らないことをチャネルやバリアを使って確認するテストを追加する
- 同一 factory で作成した複数の音声トラックに対し、それぞれ独立したソースからデータを送出できる。一方の sink にだけデータが届くことをテストで確認する
- `PeerConnection` と `AudioRtpSender` を使い、独自ソースから作成した `AudioTrack` を送信側に設定して、送信側の `AddSink` が cbs に通知されること、PCM 注入後に送信側へ届くこと、detach 時に `RemoveSink` が通知されることを確認するテストを追加する
- README と `skills/shiguredo-webrtc/SKILL.md` の公開 API 一覧を更新する
- `cargo test --workspace --features source-build`、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`python3 webrtc/run.py format --check` が成功する
- `CHANGES.md` の `## develop` に `[ADD]` が記載されている

## 解決方法

- webrtc_c に `webrtc_MediaSourceInterface_SourceState` の定数、`webrtc_AudioSourceInterface_cbs`、`webrtc_AudioSourceInterface_new` / `state` / `remote` を追加した
  - `AudioSourceInterfaceImpl` は `webrtc::Notifier<webrtc::AudioSourceInterface>` を継承し、cbs への転送だけを行う
- Rust API に `MediaSourceState`、`AudioTrackSourceHandler`、`AudioTrackSource::new_with_handler` / `state` / `remote` を追加した
  - `state` / `remote` は必須メソッドとし、実装漏れを防ぐため既定実装を置かない
- `AudioTrackSinkPtr` にポインタ同一性で比較する `PartialEq` / `Eq` を追加し、`from_raw` のテスト専用属性を削除した
- `AudioTrackSinkPtr::on_data` で登録済み sink へ 10 ms 単位の PCM を送出できること、複数 sink / 複数トラック、`remove_sink` の待機、`PeerConnection` 経由の送信を確認するテストを追加した
- `on_data` コールバック内から同じ sink の登録解除を呼ぶと自己デッドロックすることを `AudioTrackSinkHandler::on_data` に記載した
  - `AudioTrack::remove_sink` には、返った時点でコールバックが実行されておらず以後も呼ばれないことを記載した
- README、`skills/shiguredo-webrtc/SKILL.md`、`CHANGES.md` を更新した
- `cargo test --workspace --features source-build`、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`python3 webrtc/run.py format --check` が成功した
