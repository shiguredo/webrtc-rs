# webrtc-rs

[![crates.io](https://img.shields.io/crates/v/shiguredo_webrtc.svg)](https://crates.io/crates/shiguredo_webrtc)
[![docs.rs](https://docs.rs/shiguredo_webrtc/badge.svg)](https://docs.rs/shiguredo_webrtc)
[![License](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)
[![GitHub Actions](https://github.com/shiguredo/webrtc-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/shiguredo/webrtc-rs/actions/workflows/ci.yml)
[![Discord](https://img.shields.io/badge/Discord-%235865F2.svg?logo=discord&logoColor=white)](https://discord.gg/shiguredo)

## About Shiguredo's open source software

We will not respond to PRs or issues that have not been discussed on Discord. Also, Discord is only available in Japanese.

Please read <https://github.com/shiguredo/oss> before use.

## 時雨堂のオープンソースソフトウェアについて

利用前に <https://github.com/shiguredo/oss> をお読みください。

## 概要

libwebrtc の C API バインディングを Rust から安全に利用するためのライブラリです。

## 特徴

- [webrtc-build](https://github.com/shiguredo-webrtc-build/webrtc-build) でビルドされた libwebrtc を利用
- C++ の薄い C API ラッパー層と Rust の安全な API 層の 2 層構造
- `cargo build` だけでビルド
  - デフォルトでは prebuilt 済みライブラリを GitHub Releases から自動ダウンロード
  - CMake、libclang、C++ コンパイラなどのインストールは不要

## サポートプラットフォーム

- Ubuntu 26.04 LTS x86_64
- Ubuntu 26.04 LTS arm64
- Ubuntu 24.04 LTS x86_64
- Ubuntu 24.04 LTS arm64
- Ubuntu 22.04 LTS x86_64
- Ubuntu 22.04 LTS arm64
- Windows 11 x86_64
- Windows Server 2025 x86_64
- macOS Tahoe 26 arm64
- macOS Sequoia 15 arm64
- Raspberry Pi OS (64-bit) arm64
  - Debian version: 13 (trixie)

### Ubuntu の対応バージョン

直近の LTS 2 バージョンをサポートします。

### macOS の対応バージョン

直近の 2 バージョンをサポートします。

### Windows の対応バージョン

直近のバージョンをサポートします。

### Raspberry Pi OS の対応バージョン

最新 Debian バージョンのみサポートします。

> [!NOTE]
> Raspberry Pi OS (Legacy) や Raspberry Pi OS (32-bit) はサポート対象外です。

## バージョニング

- メジャーバージョンは常に 0
- マイナーバージョンは libwebrtc の m バージョンと一致 (例: 0.155.x は m155)
- パッチバージョンは同一 m バージョン内での変更時にインクリメント

## 使い方

### 依存の追加

```toml
[dependencies]
shiguredo_webrtc = "0.155"
```

### PeerConnectionFactory の生成

```rust
use shiguredo_webrtc::{
    AudioDecoderFactory, AudioDeviceModule, AudioDeviceModuleAudioLayer,
    AudioEncoderFactory, AudioProcessingBuilder, ConnectionContext, Environment,
    PeerConnectionFactory, PeerConnectionFactoryDependencies,
    PeerConnectionFactoryDependenciesParams,
    RtcEventLogFactory, Thread, VideoDecoderFactory, VideoEncoderFactory,
};
use std::sync::Arc;

pub struct FactoryHolder {
    factory: PeerConnectionFactory,
    connection_context: ConnectionContext,
    _network: Thread,
    _signaling: Thread,
}

impl FactoryHolder {
    pub fn new() -> Option<Arc<Self>> {
        let env = Environment::new();
        let mut network = Thread::new_with_socket_server();
        let mut signaling = Thread::new();
        network.start();
        signaling.start();

        let adm = unsafe {
            AudioDeviceModule::new(
                &network, &env, AudioDeviceModuleAudioLayer::Dummy,
            )
        }.ok()?;
        let mut deps = PeerConnectionFactoryDependencies::from_params(
            PeerConnectionFactoryDependenciesParams {
                network_thread: &network,
                signaling_thread: &signaling,
                adm: Some(adm),
            },
        );
        deps.set_env(Some(env.clone()));
        let event_log = RtcEventLogFactory::new();
        deps.set_event_log_factory(event_log);
        let audio_enc = AudioEncoderFactory::builtin();
        let audio_dec = AudioDecoderFactory::builtin();
        deps.set_audio_encoder_factory(&audio_enc);
        deps.set_audio_decoder_factory(&audio_dec);
        let video_enc = VideoEncoderFactory::builtin();
        let video_dec = VideoDecoderFactory::builtin();
        deps.set_video_encoder_factory(video_enc);
        deps.set_video_decoder_factory(video_dec);
        let apb = AudioProcessingBuilder::new_builtin();
        deps.set_audio_processing_builder(apb);
        deps.enable_media();

        let (factory, connection_context) =
            PeerConnectionFactory::create_modular_with_context(deps).ok()?;
        Some(Arc::new(Self {
            factory,
            connection_context,
            _network: network,
            _signaling: signaling,
        }))
    }
}
```

### フィールドトライアルの指定

libwebrtc のフィールドトライアルを指定する場合は、`FieldTrials` を `EnvironmentFactory` に設定して生成した `Environment` を使う。フィールドトライアルを指定しない場合は `Environment::new()` を使う。

```rust
use shiguredo_webrtc::{EnvironmentFactory, FieldTrials};

let mut env_factory = EnvironmentFactory::new();
env_factory.set_field_trials(
    FieldTrials::new("WebRTC-Video-PerSsrcKeyframes/Enabled/").ok()?,
);
let env = env_factory.create();
deps.set_env(Some(env.clone()));

// 指定したフィールドトライアルが有効かどうかは Environment から確認できる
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
        .lookup("WebRTC-Video-PerSsrcKeyframes")
        .ok()?,
    "Enabled"
);
```

フィールドトライアル文字列が不正な場合、`FieldTrials::new` は `Error::InvalidFieldTrials` を返す。

`EnvironmentRef` は借用型なので、借用が切れた後も `Environment` を保持したい場合は `EnvironmentRef::to_owned` で所有権を持つ `Environment` を作る。

## 対応 API

### 借用ハンドル

借用ハンドルは読み取り専用の `XxxRef` と書き換え用の `XxxRefMut` に分かれている。

- 所有型から取得する
  - `as_ref()` は `XxxRef`、`as_mut()` は `XxxRefMut` を返す (`VideoFrame::as_ref()` / `VideoFrame::as_mut()`)
  - 所有型が持つコンテナは、読み取り用と書き換え用のアクセサに分かれている (`PeerConnectionRtcConfiguration::servers()` / `servers_mut()`)
- 読み取りは `as_ref()` か、`XxxRef` と同じ名前のアクセサで行う
  - `XxxRefMut` は `Deref` を実装していない (`VideoFrameRefMut::as_ref()` / `VideoFrameRefMut::width()`)
- 生ポインタを取り出す
  - `XxxRef::as_ptr()` は `*const`、`XxxRefMut::as_mut_ptr()` は `*mut` を返す
- コンテナの要素を書き換える
  - `get_mut(index)` は要素の `XxxRefMut` を返す (`RtpCodecCapabilityVector::get_mut()`)
  - 要素が値型のコンテナは `set(index, value)` で書き込む (`VideoFrameTypeVector::set()`)
  - 範囲外の index は `get` と揃えて `None` / `Err` / `false` を返す
- handler trait とコールバックの引数のうち、書き換えが必要なものは `XxxRefMut` を取る
  - `AudioEncoderHandler::encode` は `&mut BufferRefMut<'_>` を受け取る

### PeerConnection

- `PeerConnectionFactory`
  - PeerConnection の生成
- `PeerConnection`
  - 接続の管理
- `PeerConnectionFactoryDependencies`
  - ファクトリの依存関係設定
  - `from_params(...)` でスレッドと ADM を確定する
- `PeerConnectionFactoryDependenciesParams`
  - `from_params(...)` に渡すスレッドと ADM
- `PeerConnectionFactoryOptions`
  - ファクトリオプション (暗号化無効化)
- `PeerConnectionDependencies`
  - PeerConnection の依存関係設定
  - `set_proxy(...)` で TURN 用の HTTP Proxy を設定
- `PeerConnectionRtcConfiguration`
  - ICE / 接続設定
- `ConnectionContext`
  - `default_network_manager()` / `default_socket_factory()` を取得
- `NetworkManagerRef` / `PacketSocketFactoryRef`
  - `ConnectionContext::default_network_manager()` / `default_socket_factory()` で取得
- `PeerConnectionOfferAnswerOptions`
  - Offer/Answer オプション (ICE リスタート、Simulcast レイヤー数など)
- `PeerConnectionObserver` / `PeerConnectionObserverHandler`
  - イベントコールバック
- `PeerConnectionState`
  - 接続状態
- `IceConnectionState`
  - ICE 接続状態
- `IceGatheringState`
  - ICE 収集状態
- `IceCandidateError`
  - ICE 候補エラー
- `DtlsTransport` / `DtlsTransportState`
  - DTLS トランスポートと状態取得 (`PeerConnection::lookup_dtls_transport_by_mid` で取得)
- `DtlsTransportObserver` / `DtlsTransportObserverHandler`
  - DTLS トランスポートイベント
- `TlsCertPolicy`
  - TLS 証明書ポリシー (Secure, InsecureNoCheck)
- `CreateSessionDescriptionObserver` / `CreateSessionDescriptionObserverHandler`
  - SDP 生成コールバック
- `SetLocalDescriptionObserver` / `SetLocalDescriptionObserverHandler`
  - ローカル SDP 設定コールバック
- `SetRemoteDescriptionObserver` / `SetRemoteDescriptionObserverHandler`
  - リモート SDP 設定コールバック

### メディア

- `AudioTrackSource` / `AudioTrack`
  - 音声トラック
- `AudioTrackSourceHandler` / `MediaSourceState`
  - 独自の音声ソース実装と音声ソースの状態
- `VideoTrackSource` / `VideoTrack`
  - 映像トラック
- `AdaptedVideoTrackSource`
  - アダプティブ映像ソース
- `AdaptedSize` / `AdaptFrameResult`
  - アダプティブフレーム結果
- `AudioDeviceModule`
  - 音声デバイスインターフェース
- `AudioDeviceModuleAudioLayer`
  - 音声デバイスレイヤー種別 (PlatformDefault, Dummy など)
- `AudioDeviceModuleHandler` / `AudioDeviceModuleStats`
  - カスタム ADM handler と統計
- `AudioParameters`
  - 音声パラメータ (サンプルレート、チャネル数など)
- `AudioTransport` / `AudioTransportRef` / `AudioTransportRefMut` / `AudioTransportHandler`
  - 音声トランスポート
- `MediaStreamTrack`
  - メディアストリームトラック
- `I420Buffer`
  - I420 フォーマットの映像バッファ
- `NV12Buffer`
  - NV12 フォーマットの映像バッファ
- `VideoFrameBuffer` / `VideoFrameBufferKind`
  - 映像フレームバッファ
- `VideoFrameBufferHandler` / `VideoFrameBufferHandlerAny`
  - カスタム映像バッファ実装
- `VideoFrame` / `VideoFrameRef` / `VideoFrameRefMut`
  - 映像フレーム
- `VideoFrameBuilder`
  - 映像フレーム builder
- `VideoFrameUpdateRect`
  - 映像フレームの更新領域
- `VideoRotation`
  - 映像回転情報
- `ColorSpace`
  - 色空間情報
- `AudioTrackSink` / `AudioTrackSinkHandler` / `AudioTrackSinkPtr`
  - 音声トラックシンク
- `VoiceActivityDetectorWrapper`
  - 10 ms の音声フレームから音声確率を計算する VAD
- `AvailableCpuFeatures` / `get_available_cpu_features` / `no_available_cpu_features`
  - 音声処理が利用する CPU 機能フラグ
- `VideoSink` / `VideoSinkHandler`
  - 映像フレームシンク
- `VideoSinkWants`
  - 映像シンク要求設定
- `SdpVideoFormat` / `SdpVideoFormatRef`
  - 映像フォーマット

### 映像コーデック

- `VideoCodecRef` / `VideoCodecType` / `VideoCodecStatus`
  - 映像コーデック共通型とステータス
- `ScalabilityMode`
  - スケーラビリティーモード
- `VideoFrameType` / `VideoFrameTypeVector` / `VideoFrameTypeVectorRef`
  - エンコード対象フレーム種別
- `EncodedImageBuffer` / `EncodedImage` / `EncodedImageRef`
  - エンコード済み映像データ
- `CodecSpecificInfo` / `CodecSpecificInfoRef` / `H264PacketizationMode`
  - コーデック固有情報
- `VideoEncoder`
  - カスタム映像エンコーダー
- `VideoEncoderHandler` / `VideoEncoderFactoryHandler`
  - エンコーダー / エンコーダーファクトリーの handler trait
- `VideoEncoderEncoderInfo` / `VideoEncoderSettingsRef` / `VideoEncoderRateControlParametersRef`
  - エンコーダー設定とメタ情報
- `VideoEncoderQpThresholds` / `VideoEncoderScalingSettings` / `VideoEncoderResolution` / `VideoEncoderResolutionBitrateLimits`
  - `VideoEncoderEncoderInfo` の詳細設定型
- `VideoEncoderQpThresholdsRef` / `VideoEncoderQpThresholdsRefMut` / `VideoEncoderScalingSettingsRef` / `VideoEncoderScalingSettingsRefMut` / `VideoEncoderResolutionRef` / `VideoEncoderResolutionBitrateLimitsRef` / `VideoEncoderResolutionBitrateLimitsVectorRef` / `VideoEncoderFramerateFractionInlinedVectorRef` / `VideoFrameBufferKindInlinedVectorRef`
  - `VideoEncoderEncoderInfo` の詳細設定参照型
- `VideoEncoderEncodedImageCallback` / `VideoEncoderEncodedImageCallbackRef` / `VideoEncoderEncodedImageCallbackRefMut`
  - エンコード完了 callback
- `VideoEncoderEncodedImageCallbackHandler`
  - エンコード完了 callback の handler trait
- `VideoEncoderEncodedImageCallbackResult`
  - エンコード完了 callback の戻り値
- `VideoEncoderEncodedImageCallbackResultError`
  - エンコード完了 callback のエラーコード
- `VideoEncoderEncodedImageCallbackPtr`
  - C API 側 callback ポインターのラッパー
- `VideoDecoder`
  - カスタム映像デコーダー
- `VideoDecoderHandler` / `VideoDecoderFactoryHandler`
  - デコーダー / デコーダーファクトリーの handler trait
- `VideoDecoderDecoderInfo` / `VideoDecoderSettingsRef`
  - デコーダー設定とメタ情報
- `VideoDecoderDecodedImageCallbackPtr`
  - デコード完了 callback

### RTP

- `RtpCapabilities`
  - コーデック能力
- `RtpCodecCapability`
  - 個別コーデック設定
- `RtpCodecRef` / `RtpCodecRefMut` / `RtpCodecCapabilityRef` / `RtpCodecCapabilityRefMut`
  - RTP コーデック参照型
- `RtpCodecCapabilityVector`
  - コーデック能力ベクタ
- `RtpCodecCapabilityVectorRef` / `RtpCodecCapabilityVectorRefMut`
  - コーデック能力ベクタ参照型
- `RtpEncodingParameters` / `RtpEncodingParametersVector`
  - エンコーディング設定
- `RtpEncodingParametersRef` / `RtpEncodingParametersRefMut`
  - エンコーディング設定参照型
- `RtpParameters`
  - RTP 送信パラメータ
- `DegradationPreference`
  - 映像劣化方針
- `RtpTransceiver` / `RtpSender` / `RtpReceiver`
  - トランシーバー管理
- `RtpTransceiverDirection`
  - 送受信方向
- `RtpTransceiverInit`
  - トランシーバー初期化
- `RtpCodec`
  - RTP コーデック情報
- `CodecParameterMapRef` / `CodecParameterMapRefMut` / `CodecParameterMapIter`
  - コーデックパラメータの参照型
- `Resolution`
  - 解像度
- `MediaType`
  - メディア種別 (Audio / Video)

### DataChannel

- `DataChannel`
  - 双方向データ転送
- `DataChannelInit`
  - DataChannel 初期化設定 (ordered, protocol)
- `DataChannelObserver` / `DataChannelObserverHandler`
  - データチャネルイベント
- `DataChannelState`
  - チャネル状態

### JSEP

- `SessionDescription`
  - SDP Offer/Answer
- `SdpType`
  - SDP タイプ (Offer, Answer, PrAnswer, Rollback)
- `IceCandidate`
  - ICE 候補
- `IceCandidateRef`
  - ICE 候補参照型
- `IceServer` / `IceServerVector`
  - ICE サーバー設定
- `IceServerRef` / `IceServerRefMut` / `IceServerVectorRef` / `IceServerVectorRefMut`
  - ICE サーバー参照型
- `IceTransportsType`
  - ICE トランスポートモード
- `SdpParseError`
  - SDP パースエラー

### 統計

- `RTCStatsReport`
  - 統計レポート

### SSL/TLS

- `SSLCertificateVerifier` / `SSLCertificateVerifierHandler`
  - TLS 証明書のカスタム検証
- `SSLCertificateRef`
  - SSL 証明書の参照
- `SSLCertChainRef`
  - SSL 証明書チェーンの参照
- `SSLIdentity`
  - TURN-TLS 接続でのクライアント認証 (mTLS) 用の SSL アイデンティティ

### エラー

- `RtcError`
  - libwebrtc のエラー型
- `Error` / `Result`
  - Rust エラー型

### ユーティリティ

- `Environment`
  - WebRTC 環境の初期化
- `EnvironmentRef`
  - WebRTC 環境参照型
- `EnvironmentFactory`
  - フィールドトライアルを設定した WebRTC 環境の生成
- `FieldTrials`
  - libwebrtc のフィールドトライアル
- `FieldTrialsViewRef`
  - フィールドトライアルの参照型
- `Thread`
  - スレッド管理
- `AudioEncoderFactory` / `AudioDecoderFactory`
  - 音声コーデックファクトリ
- `VideoEncoderFactory` / `VideoDecoderFactory`
  - 映像コーデックファクトリ
- `AudioProcessingBuilder`
  - 音声処理パイプライン
- `RtcEventLogFactory`
  - イベントログ
- `TimestampAligner`
  - タイムスタンプ調整
- `abgr_to_i420` / `convert_from_i420` / `convert_to_i420` / `i420_copy` / `i420_rotate` / `i420_to_nv12` / `mjpg_size` / `mjpg_to_i420` / `mjpg_to_nv12` / `nv12_copy` / `nv12_to_i420` / `yuy2_to_i420`
  - カラーフォーマット変換 (libyuv)
- `LibyuvFourcc`
  - `convert_from_i420` 用の出力フォーマット指定
- `CxxString` / `CxxStringRef` / `CxxStringRefMut` / `StringVector` / `StringVectorRef` / `StringVectorRefMut` / `MapStringStringRef` / `MapStringStringRefMut` / `MapStringStringIter`
  - C++ 標準文字列 / コンテナの Rust ラッパー
- `random_bytes` / `random_string`
  - ランダム生成
- `time_millis` / `thread_sleep_ms`
  - 時間ユーティリティ
- `version`
  - クレートのバージョン取得
- `log` / `log::Severity` / `log::LoggingConfig`
  - ログ機能 (`initialize_logging(LoggingConfig)`, `print`)
- `rtc_log_format_file`
  - ログ出力用のファイル名整形
- `rtc_log_verbose!` / `rtc_log_info!` / `rtc_log_warning!` / `rtc_log_error!`
  - ログ出力マクロ

## ビルド

### デフォルト (prebuilt)

デフォルトでは、リリース時に GitHub Actions でビルドされた prebuilt ライブラリ (Linux/macOS は `libwebrtc_c.a`、Windows は `webrtc_c.lib`) と生成済みバインディング (`bindings.rs`) を GitHub Releases から自動ダウンロードします。

**CMake、libclang、C++ コンパイラなどのインストールは不要です。**

必要なもの:

- Rust 1.95 以上
- `curl` (prebuilt ダウンロードに使用)
- `tar` (prebuilt 展開に使用)
- Linux の場合: `libx11-dev` (リンク時に必要)

```bash
# Linux
sudo apt-get install curl tar libx11-dev

# macOS は curl と tar がプリインストール済みのため追加インストール不要
```

### ソースビルド

C++ ラッパーのコード変更や、prebuilt が提供されていないプラットフォームでビルドする場合は `source-build` feature を有効にしてください。

```toml
[dependencies]
shiguredo_webrtc = { version = "0.155", features = ["source-build"] }
```

または `cargo build` 時に指定:

```bash
cargo build --features source-build
```

ソースビルドでは以下が自動的に行われます:

1. CMake のダウンロード
2. libwebrtc のダウンロード (webrtc-build の GitHub Releases から)
3. C++ ラッパーのコンパイル
4. bindgen によるバインディング生成

ソースビルドに必要なもの:

- Rust 1.95 以上
- Linux の場合:
  - C++ コンパイラ (`build-essential`)
  - `libclang-dev` (bindgen が利用)
  - `libx11-dev`
- macOS の場合:
  - Xcode Command Line Tools
- Windows の場合:
  - Visual Studio 2022 (`Desktop development with C++`)
  - `C++ Clang tools for Windows` (`Microsoft.VisualStudio.Component.VC.Llvm.Clang`)
    - `bindgen` 用の `libclang` と、静的ライブラリ作成用の `llvm-lib` として利用します
  - C++ コンパイラには libwebrtc が利用する Clang (`clang-cl`) を利用するため、別途インストールする必要はありません
  - ビルドには Ninja を利用します (自動的にダウンロードします)

```bash
# Linux
sudo apt-get install build-essential libclang-dev libx11-dev

# macOS は Xcode Command Line Tools があれば OK

# Windows は Visual Studio Installer から
#   - Desktop development with C++
#   - C++ Clang tools for Windows
# を有効化してください
```

### デバッグビルド (Windows)

libwebrtc のデバッグビルド (webrtc-build が `is_debug=true` でビルドしたもの) は、静的デバッグ CRT (`/MTd`) でコンパイルされています。
一方 Rust は、デバッグビルドであっても既定でリリース CRT (`/DEFAULTLIB:msvcrt`) をリンクします。
`msvcrt.lib` と `libcmtd.lib` はそれぞれ `/disallowlib` で相手を排除するため、この 2 つは同時にリンクできません。
その結果、libwebrtc が参照する `_CrtDbgReportW` が未解決になってリンクに失敗します。
`_CrtDbgReportW` を定義しているのは `libucrtd.lib` です。`libcmtd.lib` はこれを参照するだけで定義は持たず、`/DEFAULTLIB:libucrtd.lib` で推移的にリンクします。

この組み合わせを解消するには、**利用者側でリンクする CRT を明示的に指定する必要があります**。
ライブラリ側からは指定できません (Rust の build script が最終バイナリのリンクに影響を与えられるのは、その crate 自身のバイナリだけで、ライブラリからは届かないためです)。

Windows で `debug-build` feature を利用する場合は、次の 3 つを指定してください。

1. `WEBRTC_BUILD_ROOT` — デバッグビルドの prebuilt バイナリは提供されていないため、ローカルの webrtc-build が必須です
2. Rust 側のリンク設定 — 既定のリリース CRT を外し、libwebrtc と同じ静的デバッグ CRT をリンクします
3. C/C++ 側のコンパイル設定 — 静的デバッグ CRT でビルドし直します (rustls の `aws-lc-sys` などを使う場合に必要です)

```powershell
# ローカルの webrtc-build を指定する (デバッグビルドの prebuilt は提供されていない)
$env:WEBRTC_BUILD_ROOT = "C:\path\to\webrtc-build"

# Rust 側: 既定のリリース CRT を外し、libwebrtc と同じ静的デバッグ CRT をリンクする
$env:RUSTFLAGS = "-C link-arg=/NODEFAULTLIB:msvcrt " +
                 "-C link-arg=/DEFAULTLIB:libcmtd"

# doctest を実行する場合は rustdoc 側にも同じ指定が必要
$env:RUSTDOCFLAGS = $env:RUSTFLAGS

# C/C++ 側: rustls など C/C++ を含む依存を静的デバッグ CRT でビルドし直す
$env:CFLAGS = "/MTd"
$env:CXXFLAGS = "/MTd"

cargo build --features source-build,debug-build
```

指定の意味:

- `/NODEFAULTLIB:msvcrt`
  - Rust が既定でリンクするリリース CRT を外します
- `/DEFAULTLIB:libcmtd`
  - libwebrtc と同じ静的デバッグ CRT をリンクします。`libucrtd.lib` と `libvcruntimed.lib` はここから推移的にリンクされるため、個別の指定は不要です
- `RUSTDOCFLAGS`
  - `cargo test --doc` を実行する場合に必要です。doctest のバイナリをリンクするのは rustdoc であり、`RUSTFLAGS` ではなく `RUSTDOCFLAGS` に指定したリンカ引数が使われるためです。未設定のまま実行すると `_CrtDbgReportW` が未解決になってリンクに失敗します
- `CFLAGS` / `CXXFLAGS` の `/MTd`
  - C/C++ を含む依存 (rustls の `aws-lc-sys` など) は既定で静的リリース CRT (`/MT`) を使うため、揃えないとリンクに失敗します
  - `shiguredo_webrtc` 単体には C/C++ の依存が無いため、これらが無くてもビルドは通ります

`RUSTFLAGS` と `CFLAGS` / `CXXFLAGS` を変更した場合は、CRT が変わったオブジェクトを作り直す必要があるため、`cargo clean` してからビルドしてください。

## 環境変数

- `WEBRTC_C_TARGET`
  - ビルドターゲットを変更する場合に指定 (デフォルトはホスト環境に応じて自動判定)
- `WEBRTC_BUILD_ROOT`
  - ローカルの webrtc-build を利用する場合に指定 (`source-build` feature と併用)

## ライセンス

Apache License 2.0

```text
Copyright 2026 Wandbox LLC (Original Author)
Copyright 2026 Shiguredo Inc.

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software
distributed under the License is distributed on an "AS IS" BASIS,
WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and
limitations under the License.
```
