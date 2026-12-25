---
name: shiguredo-webrtc
description: 時雨堂の Rust 製 WebRTC ライブラリ shiguredo_webrtc (webrtc-rs) の機能・API リファレンス。PeerConnection、SDP/JSEP、DataChannel、AudioTrack/VideoTrack、RTP、DTLS、libyuv、Thread 管理、C++ 薄層ラッパー経由の libwebrtc 利用、ログマクロに関する質問時に使用。
---

# shiguredo-webrtc

libwebrtc の C API バインディングを Rust から安全に利用するためのライブラリ (webrtc-rs)。

## 特徴

- **2 層構造**: C++ 薄層 (`webrtc/` サブプロジェクトの C ラッパー) の上に Rust 安全 API を提供
- **prebuilt 利用**: `cargo build` のみで完結。デフォルトでは GitHub Releases から prebuilt 済みの `libwebrtc_c.a` (Windows は `webrtc_c.lib`) と `bindings.rs` を自動ダウンロードするため、CMake / libclang / C++ コンパイラのインストールは不要
- **`source-build` feature**: ソースから libwebrtc / C ラッパーをビルドするオプションも提供 (C++ 側を変更する場合や prebuilt が無いプラットフォーム向け)
- **マルチプラットフォーム**: Ubuntu 24.04/22.04 (x86_64/arm64)、Windows 11/Server 2025 (x86_64)、macOS Tahoe 26/Sequoia 15 (arm64)、Raspberry Pi OS (64-bit, Debian 13)
- **外部依存ゼロ**: 実行時は pure Rust バインディング (build 時のみ `bindgen`, `nojson`, `shiguredo_cmake`, `shiguredo_toml` を使用)

## バージョン情報

- crate 名: `shiguredo_webrtc`
- 現行バージョン: 0.155.x (libwebrtc m155 ベース、`webrtc-build = "m155.8059.4.1"`)
- Rust Edition: 2024
- 最小 Rust バージョン: 1.95
- ライセンス: Apache-2.0

### バージョニング規則

- メジャーバージョンは常に 0
- マイナーバージョンは libwebrtc の m バージョンと一致 (例: 0.155.x は m155)
- パッチバージョンは同一 m バージョン内での変更時にインクリメント

## テスト

`cargo test --workspace --features source-build` で C API の薄いラッパーまでを含めた単体テストを実行する。実際に映像・音声フレームが流れる統合テストは webrtc-rs 単体では扱わず、`sora-rust-sdk` 経由で行う。

薄いラッパー (`XxxRef` / `XxxRefMut` のアクセサなど) は型ごとの網羅テストを書かない。FFI の関数名とシグネチャは bindgen 生成のバインディングでコンパイル時に検査され、setter と getter の往復テストの実体は libwebrtc 側の挙動の確認になるためである。代わりに次の 3 つで守る。

- 借用ハンドル経由の書き換えが所有型に反映されることを、機構 (スカラー / map / vector / フレーム) ごとに 1 本ずつ確認する
- 型システムの保証 (`XxxRefMut` が `Deref` を実装しない / `'_` に縛る / 可変ハンドルを 2 本作れない / 汎用の生ポインタや所有権を受け取るコンストラクタが crate 外から呼べない) は、クレートドキュメントの `compile_fail` doctest で固定する
- この crate 固有のロジック (`Option` の `has` / `value` 変換、UTF-8 変換、境界チェック、既定値、判定関数) は網羅的にテストする

## ビルド設定 (`Cargo.toml` メタデータ)

- `[package.metadata.external-dependencies.webrtc-build]` で libwebrtc バージョンと URL を管理
- `[package.metadata.build-config]`:
  - `cmake-osx-deployment-target = "16.0"`
  - `android-platform = "android-24"`
  - `android-commandlinetools-version = "14742923"`
  - `android-ndk-version = "27.2.12479018"`
- features: `default = []`, `source-build`, `local-export`

## モジュール構成

`src/api/` 以下の 17 モジュールが `pub use api::*;` によりクレートルートから直接参照できる。

| モジュール | 主な型 | 用途 |
|----------|--------|------|
| `peer_connection` | `PeerConnection`, `PeerConnectionFactory`, `PeerConnectionFactoryDependencies`, `PeerConnectionFactoryDependenciesParams`, `PeerConnectionFactoryOptions`, `PeerConnectionDependencies`, `PeerConnectionRtcConfiguration`, `PeerConnectionOfferAnswerOptions`, `PeerConnectionObserver`, `PeerConnectionObserverHandler`, `SignalingState`, `PeerConnectionState`, `IceConnectionState`, `IceGatheringState`, `IceCandidateError`, `IceTransportsType`, `TlsCertPolicy`, `ConnectionContext`, `NetworkManagerRef`, `PacketSocketFactoryRef`, `IceServer`, `IceServerRef`, `IceServerVector`, `IceServerVectorRef`, `CreateSessionDescriptionObserver`, `CreateSessionDescriptionObserverHandler`, `SetLocalDescriptionObserver`, `SetLocalDescriptionObserverHandler`, `SetRemoteDescriptionObserver`, `SetRemoteDescriptionObserverHandler` | 接続の生成と管理、ICE 設定、Observer |
| `audio` | `AudioTrack`, `AudioTrackSource`, `AudioTrackSourceHandler`, `MediaSourceState`, `AudioTrackSink`, `AudioTrackSinkHandler`, `AudioTrackSinkPtr`, `AudioEncoderFactory`, `AudioDecoderFactory`, `AudioProcessingBuilder` | 音声トラックとコーデック |
| `audio_device_module` | `AudioDeviceModule`, `AudioDeviceModuleAudioLayer`, `AudioDeviceModuleHandler`, `AudioDeviceModuleStats`, `AudioParameters`, `AudioTransport`, `AudioTransportRef`, `AudioTransportHandler` | プラットフォーム音声 I/O、カスタム ADM |
| `video` | `VideoTrack`, `VideoTrackSource`, `AdaptedVideoTrackSource`, `AdaptedSize`, `AdaptFrameResult`, `VideoSink`, `VideoSinkHandler`, `VideoSinkWants` | 映像トラックとフレーム配信 |
| `media_stream` | `MediaStream`, `MediaStreamTrack` | メディアストリーム抽象化 |
| `media_types` | `MediaType` | メディア種別 (audio/video/data) |
| `data_channel` | `DataChannel`, `DataChannelInit`, `DataChannelObserver`, `DataChannelObserverHandler`, `DataChannelState` | SCTP データチャネル |
| `jsep` | `SessionDescription`, `IceCandidate`, `IceCandidateRef`, `SdpType`, `SdpParseError` | SDP / ICE Candidate |
| `rtp` | `RtpTransceiver`, `RtpSender`, `RtpReceiver`, `RtpTransceiverInit`, `RtpTransceiverDirection`, `RtpCapabilities`, `RtpCodec`, `RtpCodecRef`, `RtpCodecCapability`, `RtpCodecCapabilityRef`, `RtpCodecCapabilityVector`, `RtpCodecCapabilityVectorRef`, `RtpEncodingParameters`, `RtpEncodingParametersRef`, `RtpEncodingParametersVector`, `RtpParameters`, `Resolution`, `Priority`, `DegradationPreference`, `default_bitrate_priority` | RTP 層の送受信 |
| `video_codec_common` | `VideoFrame`, `VideoFrameRef`, `VideoFrameBuilder`, `VideoFrameBuffer`, `VideoFrameBufferKind`, `VideoFrameBufferHandler`, `VideoFrameBufferHandlerAny`, `VideoFrameUpdateRect`, `VideoRotation`, `ColorSpace`, `I420Buffer`, `NV12Buffer`, `SdpVideoFormat`, `SdpVideoFormatRef`, `ScalabilityMode`, `VideoCodecRef`, `VideoCodecType`, `VideoCodecStatus`, `VideoFrameType`, `VideoFrameTypeVector`, `VideoFrameTypeVectorRef`, `EncodedImage`, `EncodedImageRef`, `EncodedImageBuffer`, `CodecSpecificInfo`, `CodecSpecificInfoRef`, `H264PacketizationMode` | フレーム・バッファ・コーデック共通 |
| `video_encoder` | `VideoEncoder`, `VideoEncoderHandler`, `VideoEncoderFactory`, `VideoEncoderFactoryHandler`, `VideoEncoderEncoderInfo`, `VideoEncoderSettingsRef`, `VideoEncoderRateControlParametersRef`, `VideoEncoderQpThresholds`, `VideoEncoderScalingSettings`, `VideoEncoderResolution`, `VideoEncoderResolutionBitrateLimits`, `VideoEncoderEncodedImageCallback`, `VideoEncoderEncodedImageCallbackRef`, `VideoEncoderEncodedImageCallbackHandler`, `VideoEncoderEncodedImageCallbackResult`, `VideoEncoderEncodedImageCallbackResultError`, `VideoEncoderEncodedImageCallbackPtr` ほか参照型 | 映像エンコーダー (組み込み + カスタム) |
| `video_decoder` | `VideoDecoder`, `VideoDecoderHandler`, `VideoDecoderFactory`, `VideoDecoderFactoryHandler`, `VideoDecoderDecoderInfo`, `VideoDecoderSettingsRef`, `VideoDecoderDecodedImageCallbackPtr` | 映像デコーダー (組み込み + カスタム) |
| `dtls_transport` | `DtlsTransport`, `DtlsTransportState`, `DtlsTransportObserver`, `DtlsTransportObserverHandler` | DTLS トランスポートと証明書検証連携 |
| `environment` | `Environment`, `EnvironmentRef`, `EnvironmentFactory`, `FieldTrials`, `FieldTrialsViewRef` | WebRTC 環境とフィールドトライアル |
| `rtc_error` | `RtcError` | libwebrtc の `RTCError` ラッパー |
| `rtc_event_log` | `RtcEventLogFactory` | イベントログ |
| `stats` | `RTCStatsReport` | 統計情報 |

## クレートルート直下の再公開

`src/lib.rs` から参照できる主要型:

| 区分 | 型・関数 |
|------|---------|
| バージョン | `version()` |
| エラー | `Error`, `Result` |
| C++ 標準型ラッパー (`cxxstd`) | `CxxString`, `CxxStringRef`, `CxxStringRefMut`, `MapStringStringIter`, `MapStringStringRef`, `MapStringStringRefMut`, `StringVector`, `StringVectorRef`, `StringVectorRefMut` |
| libyuv | `LibyuvFourcc`, `LibyuvRotationMode`, `abgr_to_i420()`, `convert_from_i420()`, `convert_to_i420()`, `i420_copy()`, `i420_to_nv12()`, `mjpg_size()`, `mjpg_to_i420()`, `mjpg_to_nv12()`, `nv12_copy()`, `nv12_to_i420()`, `yuy2_to_i420()` |
| rtc_base | `Thread`, `TimestampAligner`, `SSLCertChainRef`, `SSLCertificateRef`, `SSLCertificateVerifier`, `SSLCertificateVerifierHandler`, `SSLIdentity`, `log` (モジュール: `Severity`, `LoggingConfig`, `initialize_logging`, `print`), `random_bytes()`, `random_string()`, `rtc_log_format_file()`, `time_millis()` |
| ログマクロ (`#[macro_export]`) | `rtc_log_verbose!`, `rtc_log_info!`, `rtc_log_warning!`, `rtc_log_error!` |
| FFI | `ffi` (`bindgen` 生成の raw バインディング。通常は利用者が直接触らない) |

## 主要な Observer / Handler trait

コールバックは trait として定義されている。`Send` 必須。

| trait | 主なメソッド | 用途 |
|-------|-------------|------|
| `PeerConnectionObserverHandler` | `on_signaling_change`, `on_connection_change`, `on_standardized_ice_connection_change`, `on_ice_gathering_change`, `on_track`, `on_remove_track`, `on_ice_candidate`, `on_ice_candidate_error`, `on_data_channel` | PeerConnection のイベント購読 |
| `DataChannelObserverHandler` | `on_state_change`, `on_message`, `on_buffered_amount_change` | DataChannel のイベント購読 |
| `DtlsTransportObserverHandler` | DTLS 状態遷移コールバック | DTLS トランスポートイベント |
| `CreateSessionDescriptionObserverHandler` | SDP 生成完了コールバック | createOffer/createAnswer 結果 |
| `SetLocalDescriptionObserverHandler` / `SetRemoteDescriptionObserverHandler` | 設定完了コールバック | setLocalDescription/setRemoteDescription 結果 |
| `VideoSinkHandler` | `on_frame(VideoFrameRef)`, `on_discarded_frame()` | 映像フレームの受信 |
| `AudioTrackSinkHandler` | 音声サンプル受信コールバック | AudioTrack シンク |
| `AudioTrackSourceHandler` | `state`, `remote`, `add_sink`, `remove_sink` | 独自音声ソース |
| `SSLCertificateVerifierHandler` | 証明書検証ロジック | DTLS カスタム証明書検証 |
| `AudioDeviceModuleHandler` | デフォルト実装 + 部分上書き方式の各種コールバック | カスタム音声デバイス |
| `AudioTransportHandler` | 音声トランスポート | カスタム音声トランスポート |
| `VideoEncoderHandler` / `VideoEncoderFactoryHandler` | エンコード / ファクトリ | カスタム映像エンコーダー |
| `VideoDecoderHandler` / `VideoDecoderFactoryHandler` | デコード / ファクトリ | カスタム映像デコーダー |
| `VideoEncoderEncodedImageCallbackHandler` | エンコード完了通知 | エンコード結果受信 |
| `VideoFrameBufferHandler` / `VideoFrameBufferHandlerAny` | フレームバッファ実装 | カスタム映像バッファ |

## PeerConnectionFactory 構築フロー

README に記載のフローを要約。`PeerConnectionFactoryDependencies::from_params` にスレッドと ADM を渡して依存を確定し、ファクトリ群を setter で設定して `PeerConnectionFactory::create_modular_with_context()` を呼び、`(PeerConnectionFactory, ConnectionContext)` を受け取る。

```rust
use shiguredo_webrtc::{
    AudioDecoderFactory, AudioDeviceModule, AudioDeviceModuleAudioLayer,
    AudioEncoderFactory, AudioProcessingBuilder, ConnectionContext, Environment,
    PeerConnectionFactory, PeerConnectionFactoryDependencies,
    PeerConnectionFactoryDependenciesParams,
    RtcEventLogFactory, Thread, VideoDecoderFactory, VideoEncoderFactory,
};

let env = Environment::new();
let mut network = Thread::new_with_socket_server();
let mut signaling = Thread::new();
network.start();
signaling.start();

let adm = unsafe {
    AudioDeviceModule::new(&network, &env, AudioDeviceModuleAudioLayer::Dummy)
}?;
let mut deps = PeerConnectionFactoryDependencies::from_params(
    PeerConnectionFactoryDependenciesParams {
        network_thread: &network,
        signaling_thread: &signaling,
        adm: Some(adm),
    },
);
deps.set_env(Some(env.clone()));
deps.set_event_log_factory(RtcEventLogFactory::new());
deps.set_audio_encoder_factory(&AudioEncoderFactory::builtin());
deps.set_audio_decoder_factory(&AudioDecoderFactory::builtin());
deps.set_video_encoder_factory(VideoEncoderFactory::builtin());
deps.set_video_decoder_factory(VideoDecoderFactory::builtin());
deps.set_audio_processing_builder(AudioProcessingBuilder::new_builtin());
deps.enable_media();

let (factory, context) =
    PeerConnectionFactory::create_modular_with_context(deps)?;
```

### フィールドトライアル

libwebrtc のフィールドトライアルは `FieldTrials` を作って `EnvironmentFactory` に設定し、生成した `Environment` を `PeerConnectionFactoryDependencies::set_env` と `AudioDeviceModule::new` (第 2 引数) に渡す。指定しない場合は `Environment::new()` を使う。

`AudioDeviceModule::new` / `new_with_handler` / `from_refcounted_ptr` の第 1 引数には、ADM のメソッドを実行する start 済みの `Thread` を渡す。`PeerConnectionFactory` に設定する場合は `PeerConnectionFactoryDependenciesParams::network_thread` に渡したのと同じ network thread を渡す。これらの関数は `unsafe fn` であり、渡した thread が ADM より長く生存し、その間停止しないことを要求する。

```rust
use shiguredo_webrtc::{EnvironmentFactory, FieldTrials};

let mut env_factory = EnvironmentFactory::new();
env_factory.set_field_trials(
    FieldTrials::new("WebRTC-Video-PerSsrcKeyframes/Enabled/")?,
);
let env = env_factory.create();
deps.set_env(Some(env.clone()));

// 有効かどうかは Environment から確認できる
assert!(
    env.field_trials()
        .is_enabled("WebRTC-Video-PerSsrcKeyframes")
);

// 無効かどうかは is_disabled で確認できる。is_enabled の否定ではないため、値が
// Enabled でも Disabled でもないフィールドトライアルと、指定していない
// フィールドトライアルは両方 false になる
assert!(
    !env.field_trials()
        .is_disabled("WebRTC-Video-PerSsrcKeyframes")
);

// 設定された値は lookup でそのまま取得できる。Enabled,offer:true のような
// パラメータも含めて返り、設定されていないフィールドトライアルは空文字列になる
assert_eq!(
    env.field_trials()
        .lookup("WebRTC-Video-PerSsrcKeyframes")?,
    "Enabled"
);
```

- `FieldTrials::new` は不正な文字列に対して `Error::InvalidFieldTrials` を返す
- フィールドトライアルを指定しない場合は `Environment::new()` を使う
- `EnvironmentRef` は借用型なので、借用が切れた後も `Environment` を保持したい場合は `EnvironmentRef::to_owned` で所有権を持つ `Environment` を作る

### Thread の扱い

`Thread` は `start()` 済みのものを `PeerConnectionFactoryDependenciesParams` の `network_thread` / `signaling_thread` に渡す。ライフサイクル (停止・破棄) は呼び出し側で管理する必要がある。一般的には `FactoryHolder` 等でまとめて保持する。

`PeerConnectionFactoryDependencies` は渡された `Thread` の借用を保持するため、`Thread` が依存より長生きしなければならない。`Thread` を先に破棄してから依存を使うコードはコンパイルエラーになる。

### PeerConnection の TURN Proxy / 暗号化無効化

- `PeerConnectionFactoryOptions` で暗号化無効化を指定可能
- `PeerConnectionDependencies::set_proxy(...)` で TURN 用の HTTP Proxy を設定

## エラー型

- `Error`: libwebrtc 由来のエラーを Rust 側に流した結果 (詳細は `src/error.rs` 参照)
- `RtcError`: libwebrtc の `RTCError` ラッパー (コードと詳細メッセージを保持)
- `Result<T>`: `std::result::Result<T, Error>` のエイリアス

## 借用型と非 null ポインタ

C API のオブジェクトは、所有型と 2 種類の借用型で扱う。

- 読み取り専用借用 `XxxRef<'a>`: `Copy` で、非 null の `*const` を保持する。書き換えメソッドは持たない
- 書き換え用借用 `XxxRefMut<'a>`: `Copy` ではなく、非 null の `*mut` と `XxxRef` の実体 (`cref`) を保持する
- 所有型は `as_ref()` / `as_mut()` で借用型を返す
- `XxxRefMut` は書き換えメソッドを持つ型にだけ作る。書き換えメソッドが無く、非 const ポインタを要求する C API に渡すこともない型には作らない (`as_mut()` で取得しても書き換える手段が無いため)
- コンテナの要素を書き換える経路として、`&mut self` を取る `get_mut(index) -> Option<XxxRefMut<'_>>` を用意する。要素が値型のコンテナは `set(index, value) -> bool` で書き込む。戻り値を `'_` に縛る点と、所有型が自身のポインタから要素のハンドルを組み立てる点は他の可変アクセサと同じ
- 範囲外の index は、そのコンテナの `get` の戻り値と揃える (`Option` なら `None`、`Result` なら `Err(Error::OutOfIndex)`、`set` なら `false`)
- C++ 側が所有し、Rust 側のハンドラが状態として保持する必要があるポインタは、ライフタイムを持たない `XxxPtr` 型 (`AudioTransportPtr` / `VideoDecoderDecodedImageCallbackPtr`) で扱う。借用型 (`XxxRef` / `XxxRefMut`) は所有型の借用に縛られるため、ハンドラが保持できない

`XxxRefMut` に `Deref` は実装しない。`Deref` の `Target` は `XxxRef<'a>` に固定され、`deref()` が返す参照の中身が `'a` を持つため、`Copy` でその値を借用の外へ持ち出せてしまう。持ち出したハンドルから得た借用 (例: `BufferRef::data()`) を保持したまま `XxxRefMut` の書き換えメソッドを呼ぶと、C++ 側の再確保で解放された領域を読む safe な use-after-free になる。

- 読み取りアクセサは `XxxRef` に書き、`XxxRefMut` には同じシグネチャの転送メソッド (`self.cref.xxx()` の 1 行) を用意する
- 借用や借用ハンドルを返す転送メソッドの戻り値は `'_` に短縮する。`XxxRef<'a>` を返すと借用の外へ持ち出せてしまう
- `XxxRefMut::as_ref(&self) -> XxxRef<'_>` も同じ理由でライフタイムを `&self` に縛る

`&mut self` を取る可変アクセサ (`XxxRefMut::parameters_mut` / `cast_to_codec_mut` / `codec_mut` など) の戻り値も `'_` に縛る。`'a` を返すと借用が呼び出しで切れてしまい、同じオブジェクトへの可変ハンドルを 2 本作れてしまう。可変ハンドルは `unsafe impl Send` なので、別スレッドから同時に書き換えると C++ 側のコンテナ (std::map など) が壊れるか二重解放になる。

- 所有型の `as_mut().xxx_mut()` のような委譲は、戻り値が一時値の借用になってコンパイルできない。所有型側は自身のポインタから直接ハンドルを組み立てる

非 null ポインタは `NonNull` と `ConstNonNull` で表す。`ConstNonNull` は std の `NonNull` が `*mut T` 用の API しか持たないため crate 側で用意している非 null の `*const T` で、借用ハンドルの内部表現にしか使わないためクレート内部の型 (`pub(crate)`) として扱う。

- C API が返すポインタは `expect_non_null` / `expect_non_null_const` で null 検査してから保持する
- 借用型の `from_raw` / `from_ptr` と、所有権を受け取る `from_unique_ptr` は借用先の寿命や所有権を型で保証できないため `pub(crate)` にしてある。クレート外からは `as_ref()` / `as_mut()` と通常の API を使う。ただし外部が生成・所有するポインタを所有権または参照カウントごと引き受ける必要がある場合 (JNI から渡されたポインタを取り込む場合など) に限り、用途を限定した `unsafe fn` は公開してよい。その場合は `# Safety` にポインタの出所と所有権・参照カウントの契約、誤用した場合の帰結を書く (`AudioDeviceModule::from_refcounted_ptr`)
- `pub(crate)` にしたコンストラクタは safe なままでよい。`# Safety` は書かず、crate 内部専用であることと、同じポインタを 2 回渡すと二重解放になるなどの不変条件を書く
- C API の読み取り専用の借用を返す getter は `XxxRef` が、可変参照を返す getter は `XxxRefMut` が使う (`cast_mut()` は使わない)
- `_get_const` / `_vector_get_const` / `_inlined_vector_get_const` がある場合、読み取り経路 (所有型の `&self` からコピーや借用を作る場合を含む) は必ず `_const` 版を使う。可変版は書き換える場合だけ使う

### 例外: 共有可変ハンドル (`NetworkManagerRef` / `PacketSocketFactoryRef`)

この 2 型だけは `ConstNonNull` ではなく非 null の `*mut` を保持し、`XxxRefMut` を持たず `XxxRef` だけで扱う。他の借用型と制約の向きが逆だからである。

- 保持するポインタ: C++ 側の `ConnectionContext::default_network_manager` / `default_socket_factory` は const メソッドだが非 const ポインタを返す。`BasicPortAllocator` はそれを `NetworkManager* network_manager_` / `PacketSocketFactory* const socket_factory_` として保持し、後から network thread で非 const メソッド (`StartUpdating` / `GetAnyAddressNetworks` など) を呼んで書き換える。借用先は読み取り専用ではないため、`*const` にすると C++ の実態と合わない
- 排他を主張しない: そのポインタは `set_proxy` を通して複数の `BasicPortAllocator` で共有される。唯一所有には決してならないので `&mut ConnectionContext` を要求できず、`XxxRefMut` は作れない。`XxxRefMut` のライフタイムを `&mut ConnectionContext` に縛るという排他の表現が使えないためである
- `&self` で取得できる: `XxxRef` が保持するのはポインタ値であり参照ではない。`&NetworkManagerRef` を複数持っても NetworkManager への参照が複数あることにはならず、aliasing 規則に抵触しない。したがって getter を `&self` にできる
- ライフタイムは残す: `PhantomData<&'a ConnectionContext>` は「借用先が生存している間だけ有効」を表すために維持する。`AudioTransportPtr` がライフタイムを落としているのとは逆に、こちらはライフタイムを型で表せるが排他を表せないことが理由である
- Rust 側から操作しない: `as_mut_ptr()` は `pub(crate)` にし、C API に渡すときだけ使う。`NetworkManager` の参照を Rust 側で作らないため、C++ が後から書き換えても aliasing 違反にならない

## 参照カウント管理

libwebrtc の `scoped_refptr` 相当を Rust 側で安全に扱うための型:

- refcounted ハンドル (`RefCountedHandle` / `ScopedRef` / `ScopedRefConst`) はクレート内部の機構で、`pub(crate)` として扱う
- 生ポインタを保持する型 (`PeerConnection`, `DataChannel`, `RtpTransceiver` 等) は `Send` / 適切な場合 `Sync` が実装されている

## libyuv

色フォーマット変換をバンドル。`LibyuvFourcc` (Argb, Bgra, Mjpg) でピクセルフォーマットを表現し、`LibyuvRotationMode` (Rotate0/90/180/270) で回転を指定する。主な関数:

- I420 ↔ 他フォーマット: `convert_from_i420`, `convert_to_i420`, `i420_to_nv12`, `nv12_to_i420`, `abgr_to_i420`, `yuy2_to_i420`
- コピー: `i420_copy`, `nv12_copy`
- MJPEG: `mjpg_size`, `mjpg_to_i420`, `mjpg_to_nv12`

## ログ機能

- `log` モジュール (`rtc_base::logging::log`):
  - `Severity` enum (`Verbose`, `Info`, `Warning`, `Error`, `None`, `Unknown(i32)`)
  - `LoggingConfig` (new / set_* / getter で `min_severity` / `debug_severity` / `log_thread` / `log_timestamp` / `log_queue_name` / `log_to_stderr` / `log_prefix` を設定できる)
  - `initialize_logging(LoggingConfig)`, `print(severity, file, line, message)`
- ログマクロ: `rtc_log_verbose!`, `rtc_log_info!`, `rtc_log_warning!`, `rtc_log_error!`
  - 内部で `rtc_log_format_file(env!("CARGO_PKG_NAME"), file!())` を呼んで `<crate>::<filename>` 形式に整形する

## ビルド

- `cargo build`: prebuilt 済みの `libwebrtc_c.a` / `webrtc_c.lib` と `bindings.rs` を GitHub Releases から自動ダウンロード (CMake / libclang / C++ コンパイラ不要)
- `cargo build --features source-build`: ソースから C++ ラッパーと bindgen を実行 (`shiguredo_cmake` 経由で CMake を取得)
- ビルド設定は `Cargo.toml` の `[package.metadata.build-config]` / `[package.metadata.external-dependencies]` で管理
- 環境変数: `WEBRTC_C_TARGET` でターゲットを明示指定可能 (デフォルトはホスト環境から自動判定)

### 必要なツール

- prebuilt: Rust 1.95+ / `curl` / `tar` / (Linux のみ) `libx11-dev`
- source-build (Linux): 上記 + `build-essential`, `libclang-dev`
- source-build (macOS): 上記 + Xcode Command Line Tools
- source-build (Windows): 上記 + Visual Studio 2022 (`Desktop development with C++` + `C++ Clang tools for Windows`)
  - `C++ Clang tools for Windows` は bindgen 用の `libclang` と静的ライブラリ作成用の `llvm-lib` として使う
  - C++ コンパイラには libwebrtc に含まれる `clang-cl` を使うため、別途インストールは不要
  - Ninja はビルド時に自動でダウンロードされる
  - `debug-build` feature を使う場合は追加の指定が必要 (README の「デバッグビルド (Windows)」を参照)

## ワークスペース構成

- ルートクレート `shiguredo_webrtc` (`/Cargo.toml`)
- サンプル群 `examples/*` (お手本として性能と堅牢性を両立させる方針)

## Rust 側で完結する範囲

本 skill は Rust API のみを対象とする。C++ → C ラッパー (`webrtc/` サブプロジェクト) の設計・実装・移植ルールは `libwebrtc-c` skill を参照。
