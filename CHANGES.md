# 変更履歴

- CHANGE
  - 下位互換のない変更
- UPDATE
  - 下位互換がある変更
- ADD
  - 下位互換がある追加
- FIX
  - バグ修正

## develop

- [CHANGE] 公開 enum の数値変換 API を `from_raw` / `to_raw` に統一する
  - `from_int` / `to_int` を削除し、`from_raw` / `to_raw` に変更する
  - `Severity::Raw(i32)` を `Severity::Unknown(i32)` に改名する
  - @melpon
- [CHANGE] `AudioTrackSinkHandler::on_data` のシグネチャを変更し、`absolute_capture_timestamp_ms` と `RtpPacketInfos` を受け取れるようにする
  - `AudioTrackSinkHandler::on_data` に `absolute_capture_timestamp_ms: Option<i64>` と `packet_infos: RtpPacketInfosRef<'_>` を追加する
  - `AudioTrackSinkPtr` を追加し、`on_data` で sink へ音声データを流せるようにする
  - webrtc_c の `webrtc_AudioTrackSinkInterface_cbs::OnData` を 7 引数版に合わせ、`webrtc_AudioTrackSinkInterface_OnData` を追加する
  - @melpon
- [CHANGE] `FrameTransformerHandler::transform` のシグネチャを変更し、配送ハンドルで変換後フレームを配送するようにする
  - 戻り値を `Option<TransformableFrame>` から `()` に変更し、引数に `TransformedFrameDelivery` を追加する
  - `transform` の中で配送ハンドルの `send` を呼ぶ場合は同期配送、別スレッドへ移して呼ぶ場合は非同期配送になる
  - @melpon
- [CHANGE] `FrameTransformer` を 1 エンドポイント専用にし、`FrameTransformerHandler` から `Sync` 要求を外す
  - `RtpSender::set_frame_transformer` / `RtpReceiver::set_frame_transformer` が `FrameTransformer` を値で受け取るようになり、同じ transformer を複数のエンドポイントへ設定できなくなる
  - `FrameTransformerHandler` は `Send` のみを要求し、`Sync` を要求しなくなる。1 エンドポイント内の複数 SSRC (simulcast) は同じ transformer が扱う
  - @melpon
- [CHANGE] `TransformableFrameDirection` の `Unknown(i32)` を削除し、値を持たない `Unknown` と定義外の値を保持する `Other(i32)` を用意する
  - @melpon
- [ADD] `MediaType`、`IceTransportsType`、`RtpTransceiverDirection` に不足していた variant と C API の定数を追加する
  - `MediaType` に `Data` / `Unsupported` / `Any`、`IceTransportsType` に `None` / `NoHost` / `All`、`RtpTransceiverDirection` に `Inactive` / `Stopped` を追加する
  - webrtc_c に `webrtc_MediaType_DATA` / `webrtc_MediaType_UNSUPPORTED` / `webrtc_MediaType_ANY`、`webrtc_PeerConnectionInterface_IceTransportsType_kNone` / `webrtc_PeerConnectionInterface_IceTransportsType_kNoHost` / `webrtc_PeerConnectionInterface_IceTransportsType_kAll`、`webrtc_RtpTransceiverDirection_kInactive` / `webrtc_RtpTransceiverDirection_kStopped` を追加する
  - @melpon
- [ADD] 数値 enum の `from_raw` / `to_raw` を公開する
  - 片方向だけだった変換関数と非公開だった変換関数を公開し、すべての数値 enum で両方向の変換を利用できるようにする
  - 未知の値を保持するバリアントがない enum の `from_raw` は、未知の値に対して `None` を返す
  - `LibyuvFourcc` の raw 値は `u32`、そのほかの enum の raw 値は `i32` とする
  - @melpon
- [ADD] 音声フレームのミックスとリサンプルを行えるようにする
  - `AudioFrame` / `PushResamplerInt16` / `remix_and_resample` を追加する
  - `AudioFrame` にミュート状態の取得と設定、`copy_from` と `Clone` を追加する
  - webrtc_c に `webrtc_AudioFrame` / `webrtc_PushResamplerInt16` / `webrtc_voe_RemixAndResample` を追加する
  - @melpon
- [ADD] `VoiceActivityDetectorWrapper` と `AvailableCpuFeatures` を追加する
  - 10 ms の音声フレームから音声確率を計算する VAD を利用できるようにする
  - 実行環境で利用可能な CPU 機能を取得し、VAD の生成時に指定できるようにする
  - webrtc_c に `webrtc_VoiceActivityDetectorWrapper` と `webrtc_AvailableCpuFeatures` を追加する
  - @melpon
- [ADD] `TransformableAudioFrame` と `TransformableAudioFrameType` を追加する
  - `FrameTransformer` のハンドラで受け取った音声フレームを `TransformableAudioFrame` へダウンキャストし、CSRC / シーケンス番号 / absolute capture timestamp / フレーム種別 / audio level を取得できる
  - audio level を変更できるフレームでは `set_audio_level` で書き換えられる
  - webrtc_c に `webrtc_TransformableAudioFrameInterface` の getter / setter とキャスト関数を追加する
  - @melpon
- [ADD] webrtc_c に `webrtc_TransformableFrameInterface_Direction` の typedef と定数を追加する
  - @melpon
- [ADD] `WinsockInitializer` を追加する
  - Windows で libwebrtc がソケットを使う前に Winsock を初期化できるようにする
  - webrtc_c に `webrtc_WinsockInitializer` を追加する
  - @melpon
- [ADD] `FrameTransformer` で変換後フレームを非同期に配送できるようにする
  - `FrameTransformerHandler::transform` に配送ハンドル `TransformedFrameDelivery` を渡し、`transform` から戻った後に別スレッドから `send` で配送できる
  - `TransformedFrameDelivery` に `start_short_circuiting` / `stop_short_circuiting` を追加する
  - webrtc_c に `webrtc_TransformedFrameCallback_StartShortCircuiting` / `webrtc_TransformedFrameCallback_StopShortCircuiting` を追加する
  - @melpon
- [ADD] `RtpPacketInfo` / `RtpPacketInfos` / `AbsoluteCaptureTime` を追加する
  - 音声・映像フレームを組み立てた RTP パケットの情報を保持する型を追加し、各フィールドを読み書きできるようにする
  - `RtpPacketInfos::new` で `RtpPacketInfo` のベクタから生成でき、`len` / `is_empty` / `get` で要素を参照できる
  - webrtc_c に `webrtc_RtpPacketInfo` / `webrtc_RtpPacketInfos` / `webrtc_AbsoluteCaptureTime` を追加する
  - @melpon
- [ADD] 独自の `AudioSourceInterface` を実装できるようにする
  - `AudioTrackSourceHandler` と `AudioTrackSource::new_with_handler` を追加し、音声トラックごとに独立した音声ソースを利用できるようにする
  - `MediaSourceState` / `AudioTrackSource::state` / `AudioTrackSource::remote` と `AudioTrackSinkPtr` の `PartialEq` / `Eq` を追加する
  - webrtc_c に `webrtc_AudioSourceInterface_cbs` / `webrtc_AudioSourceInterface_new` / `webrtc_AudioSourceInterface_state` / `webrtc_AudioSourceInterface_remote` と `webrtc_MediaSourceInterface_SourceState` を追加する
  - @melpon

## 0.160.0

**リリース日**: 2026-12-08

- [CHANGE] コーデックパラメータの借用ラッパーを `CodecParameterMapRef` / `CodecParameterMapRefMut` に変更する
  - `SdpAudioFormat` / `SdpVideoFormat` / `RtpCodec` / `RtpCodecCapability` の `parameters` / `parameters_mut` の戻り値と、`SdpAudioFormat::new_with_parameters` / `SdpAudioFormat::set_parameters` の引数の型を `MapStringStringRef` / `MapStringStringRefMut` から変更する
  - `webrtc::CodecParameterMap` 用のラッパーを新設し、`std::map<std::string, std::string>` 用の `MapStringStringRef` / `MapStringStringRefMut` はそのまま残す
  - @voluntas
- [ADD] `PeerConnectionRtcConfiguration` に受信音声の jitter buffer 設定の取得・設定口を追加する
  - `audio_jitter_buffer_max_packets` / `audio_jitter_buffer_fast_accelerate` / `audio_jitter_buffer_min_delay_ms` の getter / setter を追加する
  - 受信側の NetEq にだけ影響し、PeerConnection の生成時に固定される。生成後に `set_configuration` を呼ぶ場合は生成時と同じ jitter buffer 値で `PeerConnectionRtcConfiguration` を作る
  - webrtc_c に `webrtc_PeerConnectionInterface_RTCConfiguration_get_audio_jitter_buffer_*` / `webrtc_PeerConnectionInterface_RTCConfiguration_set_audio_jitter_buffer_*` を追加する
  - @melpon
- [UPDATE] libwebrtc m160 (m160.8195.0.1) に上げる
  - libwebrtc のリリースビルドではログのデバッグ出力が既定で無効になる。出力する場合は `LoggingConfig::set_debug_severity` でしきい値を指定する
  - コンテキスト付きの `PeerConnectionFactory` のプロキシには network thread を渡す
  - `LogSink` の C ラッパーは `LogLineRef` を受け取る `OnLogMessage` を実装する
  - @voluntas

## 0.157.0

**リリース日**: 2026-11-11

- [UPDATE] libwebrtc m157 (m157.8103.4.0) に上げる
  - `PeerConnectionFactoryDependencies::worker_thread` と worker thread を受け取る `CreatePeerConnectionFactory` が非推奨になったが、webrtc-c はどちらも利用していないため影響はない
  - `CopyOnWriteBuffer` のポインタと長さを受け取るコンストラクタが非推奨になり、`std::span` を受け取るコンストラクタが追加されたため、`webrtc_DataChannelInterface_Send` は `std::span` 版を使う
  - libwebrtc が廃止した統計項目の削除に伴い、`RTCStatsReport::to_json` の出力から `totalEncodedBytesTarget` が無くなる
  - @melpon

## 0.156.2

**リリース日**: 2026-11-11

- [CHANGE] MSRV (rust-version) を 1.95 に上げる
  - `rust-toolchain.toml` のツールチェーンも MSRV と同じ 1.95 に揃える
  - @melpon
- [CHANGE] `PeerConnectionFactoryDependencies` の構築 API を `from_params` に集約する
  - `PeerConnectionFactoryDependencies::new` を削除し、`PeerConnectionFactoryDependencies::from_params` と `PeerConnectionFactoryDependenciesParams` を追加する。`network_thread` / `signaling_thread` / `adm` を `PeerConnectionFactoryDependenciesParams` で受け取り、構築時に確定する。`new` を呼んでいた `Default` も合わせて削除する
  - `PeerConnectionFactoryDependencies` が `from_params` に渡された `Thread` の借用を保持するようになり、ライフタイムパラメータ `'a` を持つ。`Thread` を先に破棄してから依存を使うコードはコンパイルエラーになる。依存は `Thread` の生ポインタを C++ 側に保存するため、`Thread` が先に破棄されると use-after-free になる
  - `PeerConnectionFactoryDependencies::set_network_thread` / `set_signaling_thread` / `set_audio_device_module` を削除する。これらの値は `from_params` で確定するため setter で差し替えられない
  - `set_audio_device_module` が持っていた ADM のスレッドと network thread の一致検査は `from_params` に移る。network thread を差し替える経路が無くなるため、設定順で検査を回避できなくなる
  - network thread を指定しない状態が無くなったため、network thread 未設定時の panic は発生しなくなる。libwebrtc が内部で network thread を生成する経路も塞がれる
  - `from_params` は `adm` を値で受け取る。ADM の最後のハンドルはどのスレッドで破棄してもよく、破棄は ADM がメソッドを実行するスレッドで行われる。そのスレッドを停止した後に最後のハンドルを破棄すると panic する
  - C API の `webrtc_PeerConnectionFactoryDependencies_get_network_thread` は変更しない。Rust 側で唯一の利用者だった `set_audio_device_module` が無くなるため、Rust からは呼ばなくなる
  - @melpon
- [CHANGE] `AudioDeviceModule` にメソッドを実行するスレッドを指定するようにする
  - `AudioDeviceModule::new` / `new_with_handler` / `from_refcounted_ptr` が `&Thread` を第 1 引数で受け取る。`PeerConnectionFactory` に設定する場合は `PeerConnectionFactoryDependenciesParams::network_thread` に渡したのと同じ network thread を渡す
  - `AudioDeviceModule` が指定されたスレッドを保持し、`init` / `recording_devices` / `recording_device_name` / `set_recording_device` の呼び出しを `BlockingCall` でそのスレッド上で実行する。これにより Rust 側の直接操作と libwebrtc の利用が同じスレッドに揃う
  - `AudioDeviceModule` に `Send` と `Sync` を実装する。`init` / `recording_devices` / `recording_device_name` / `set_recording_device` が `&self` を取り、複数のスレッドから同時に呼び出しても実行は保持したスレッドで直列化される。複数のスレッドで共有するために `Mutex` は要らない
  - `AudioDeviceModule::as_ptr` / `as_refcounted_ptr` は `unsafe fn` になり、返り値をこの ADM がメソッドを実行するスレッドからのみ使うことを要求する。生ポインタを使った libwebrtc の呼び出しは、この型のメソッドが持つスレッドの直列化を通らない
  - `new` / `new_with_handler` / `from_refcounted_ptr` は `unsafe fn` になり、渡したスレッドが ADM より長く生存することと、ADM の生存中は停止させないことを要求する
  - `init` / `recording_devices` / `recording_device_name` / `set_recording_device` は、保持したスレッドが停止している場合に panic する。停止中のスレッドではメソッドが実行されないため、未実行の結果を返さない
  - `AudioDeviceModuleHandler` の読み取り専用メソッド 28 個が `&mut self` から `&self` になる。`&mut self` で実装していたハンドラは書き換えが必要になる
  - `AudioDeviceModuleHandler` のメソッドの実行中に、同じ ADM のメソッドを呼び出してはならない。ハンドラを可変参照で借りたまま別のメソッドを実行しようとするため、二重借用によりプロセスが異常終了する。この終了は `catch_unwind` では捕捉できない
  - `from_params` が、ADM が保持するスレッドと `PeerConnectionFactoryDependenciesParams::network_thread` の食い違いを検出して panic する
  - webrtc_c に `webrtc_PeerConnectionFactoryDependencies_get_network_thread` を追加する
  - @melpon
- [CHANGE] `Thread::blocking_call` が停止中のスレッドで panic するようにする
  - 停止中のスレッドでは libwebrtc がクロージャを実行せずに戻るため、戻り値から未実行を判別できず、既定値を成功の結果として扱えてしまう
  - 停止中のスレッドでは panic するため、呼び出し前の確認は不要
  - 未実行時に `R::default()` を返さなくなったため `R: Default` 境界が不要になる
  - @melpon
- [CHANGE] `PeerConnectionFactoryDependencies::set_worker_thread` を削除する
  - libwebrtc が `PeerConnectionFactoryDependencies::worker_thread` を非推奨にし、network thread と別の worker thread を渡す用途を廃止したため、対応する C API の `webrtc_PeerConnectionFactoryDependencies_set_worker_thread` も削除する
  - worker thread を指定しない場合は network thread が worker thread として使われるため、`set_worker_thread` に network thread を渡していた利用者は呼び出しを削除するだけでよい
  - @melpon
- [CHANGE] `log::LogSinkHandler` で同じ sink の callback が同時に呼ばれても安全に使えるようにする
  - `log::LogSinkHandler` は `Send + Sync` を要求し、`on_log_message` は `&self` を受け取る
  - ログは出力したスレッドでそのまま sink へ届くため、同じ sink の `on_log_message` は複数のスレッドから同時に呼ばれ得る。callback の入口で可変参照を作らず、共有参照として扱う
  - 可変状態を持つ実装は `Mutex` や atomic などで自身で保護する
  - @melpon
- [CHANGE] C/C++ の WHIP / WHEP サンプル (`webrtc/src/whip.c` / `whep.c` / `whip.cpp` / `whep.cpp`) と、対応する CMake ターゲット (`whip_c` / `whep_c` / `whip_cpp` / `whep_cpp`) を削除する
  - どのサポートプラットフォームでもビルドできず、C API / C++ API の利用例として機能していなかった
  - 利用例は Rust の `examples/whip` / `examples/whep` を参照する。C API 本体 (`webrtc/src/webrtc_c/`) と `webrtc_c.h` はそのまま残る
  - @melpon
- [ADD] `Thread::is_quitting` を追加する
  - `quit` / `stop` の後は `true` になり、`stop` で join したスレッドを `start` で再開すると `false` に戻る
  - 停止中のスレッドでは `Thread::blocking_call` が panic するが、`start` 済みかどうかはこの関数では判定できない
  - webrtc_c に `webrtc_Thread_IsQuitting` を追加する
  - @melpon
- [UPDATE] libwebrtc m156 (m156.8078.5.1) に上げる
  - @melpon
- [UPDATE] 依存ライブラリを更新する
  - ビルド依存の `bindgen` を 0.73 に、`shiguredo_toml` を 2026.3 に更新する
  - `rustls` を 0.23.46 に、`rustls-platform-verifier` を 0.7.1 に更新する
  - @melpon
- [UPDATE] Windows のビルドで libwebrtc が利用する Clang (clang-cl) と libc++ を利用するようにする
  - MSVC (cl.exe) と MSVC STL ではなく libwebrtc と同じコンパイラと標準ライブラリを使い、C++ の型やシンボルの解釈を libwebrtc と一致させる
  - C++ コンパイラに libwebrtc に含まれる `clang-cl.exe` を指定する。GCC 互換のオプションは `/clang:` を経由して渡す
  - C++ のターゲットを CRT 静的リンクにし、例外処理を明示的に有効にする。C のターゲットも同じ CRT を選ぶようにする
  - CMake のジェネレータを Ninja にする。Ninja は環境に依存しないよう自動でダウンロードする
  - 静的ライブラリの作成には Visual Studio の `llvm-lib.exe` を使う。WebRTC の Clang には `llvm-lib.exe` が含まれないため
  - @melpon
- [UPDATE] Windows のデバッグビルドで `RUSTFLAGS` が不足している場合に、ビルド時に検出して対処方法を案内するようにする
  - libwebrtc のデバッグビルドは静的デバッグ CRT (`/MTd`) でコンパイルされており、Rust が既定でリンクするリリース CRT と衝突する
  - ライブラリの build script からは最終バイナリのリンクを変更できないため、利用者が `RUSTFLAGS` を指定する必要がある
  - `cargo test --doc` のバイナリをリンクするのは rustdoc であり、`RUSTFLAGS` ではなく `RUSTDOCFLAGS` に指定したリンカ引数が使われる。不足していれば同じように検出して案内する
  - C/C++ を含む依存を併用する場合は `CFLAGS`/`CXXFLAGS` も必要だが、依存の有無は build script から知り得ないため検査せず、案内だけを行う
  - @melpon

### misc

- [UPDATE] `Thread::blocking_call` を停止中のスレッドで呼び出してはならないことを Rustdoc に明記する
  - 停止中のスレッドではクロージャは実行されず panic する
  - @melpon
- [FIX] `AudioDeviceModule` と `DtlsTransport` のスレッド契約のドキュメントが誤っていてデバッグビルドでスレッド違反になる問題を修正する
  - `AudioDeviceModule` のメソッドは生成時に指定したスレッドで実行され、`RTC_DCHECK` が有効なデバッグビルドであればプラットフォームを問わず違反が検出される
  - `PeerConnectionFactory` に渡した場合は network thread がそのスレッドになる
  - `DtlsTransport` の observer の登録と解除は、この transport を生成したネットワークスレッドから行う
  - `DtlsTransport` の observer の登録と解除を行うテストをネットワークスレッド経由にし、ネットワークスレッドにソケットサーバーを用意する
  - @melpon

## 0.156.0

**リリース日**: 2026-10-11

- [UPDATE] libwebrtc m156 (m156.8078.3.3) に上げる
  - @melpon

## 0.155.0

**リリース日**: 2026-10-08

- [UPDATE] libwebrtc m155 (m155.8059.4.1) に上げる
  - @melpon

## 0.154.1

**リリース日**: 2026-10-08

- [CHANGE] `RawBufferWriter::write` を `unsafe fn` にする
  - 書き込み先の容量を超えないことの保証を、呼び出し側の責任として `unsafe` で明示する
  - `AudioDecoderHandler` のシグネチャは変わらない
  - @melpon
- [CHANGE] 借用型 `XxxRef` を読み取り専用にし、書き換え用の `XxxRefMut` を追加する
  - `XxxRef` から可変アクセサを外して `Copy` にし、`XxxRefMut` に移す
  - `XxxRef` は `ConstNonNull`、`XxxRefMut` は `NonNull` を保持し、`const` を外すキャストを全廃する
  - 読み取り専用の借用を返す C API の getter に `_const` 版を追加し、`MapStringString` を `MapStringStringRef` / `MapStringStringRefMut` に分ける
  - 所有型に `as_mut` を追加し、`RtpCapabilities::codecs` / `PeerConnectionRtcConfiguration::servers` などを `&self` の読み取りと `&mut self` の書き換えに分ける
  - `XxxRef::from_raw` / `CxxStringRef::from_ptr` は `pub(crate)` になり、`NonNull` ではなく `ConstNonNull` を受け取るようになる
    - 借用先の寿命を型で保証できないため、外部に公開しない
  - `XxxRefMut` は `Deref` を実装せず、読み取りアクセサは転送メソッドと `as_ref()` で提供する
    - `Deref` だと `'a` を持つ `XxxRef` を借用の外へ持ち出せてしまい、書き換えで safe な use-after-free を作れてしまうため
  - `&mut self` を取る可変アクセサ (`parameters_mut` / `cast_to_codec_mut` / `codec_mut` / `simulcast_stream_mut`) の戻り値を `'_` に縛る
    - `'a` を返すと借用が呼び出しで切れて、同一オブジェクトへの可変ハンドルを 2 本作れてしまうため
  - `XxxRef::as_ptr` の戻り値を `*const` にし、書き換え用の `XxxRefMut::as_mut_ptr` を追加する (`as_ptr` を持つ `RtpCodecRef` / `SSLCertificateRef` / `CxxStringRef` など 11 型)
  - 未使用だった `VideoDecoderDecodedImageCallbackRef` を削除し、デコード完了 callback は `VideoDecoderDecodedImageCallbackPtr` に集約する
  - @melpon
- [CHANGE] 借用先を書き換える API の引数を `XxxRefMut` に変える
  - `AudioEncoderHandler::encode` は `&mut BufferRefMut<'_>`、`AudioDecoderHandler::generate_plc` は `&mut BufferS16RefMut<'_>` を受け取る
  - `VideoDecoderDecodedImageCallbackPtr::decoded` は `VideoFrameRefMut<'_>` を受け取り、`VideoEncoderEncodedImageCallback::on_encoded_image` は `&mut self` になる
  - `VideoEncoder::register_encode_complete_callback` は `VideoEncoderEncodedImageCallbackRefMut` を受け取る
  - `AudioTransport` の `recorded_data_is_available` / `need_more_play_data` / `pull_render_data` は `&mut self` になる
  - `VideoEncoderEncodedImageCallbackPtr::from_ref` を削除し、代わりに書き換え用の `from_mut` を追加する
  - @melpon
- [CHANGE] 所有権や生ポインタを受け取るコンストラクタを `pub(crate)` にする
  - `CxxString::from_unique` と `RtcError` / `SdpParseError` / `SessionDescription` の `from_unique_ptr` を外部公開 API から外し、C API の内部機構として限定する
  - `RtpCapabilities::from_raw` / `RtpParameters::from_raw` / `RtpEncodingParametersVector::clone_from_raw` / `VideoDecoderDecodedImageCallbackPtr::from_raw` / `VideoEncoderEncodedImageCallbackPtr::from_raw` も同様に `pub(crate)` にする
  - 所有権や生ポインタをそのまま受け取る関数を外部に公開すると、二重解放や use-after-free を safe Rust で起こせてしまう
  - @melpon
- [CHANGE] webrtc_c の `webrtc_Buffer_data` / `webrtc_BufferS16_data` を `_const` にリネームし、可変版を追加する
  - `rtc::Buffer::data()` は可変参照を返す版と const 参照を返す版の両方があるため、`webrtc_Buffer_data` を可変版、`webrtc_Buffer_data_const` を読み取り専用版にする
  - C 側の呼び出しは `webrtc_Buffer_data` / `webrtc_BufferS16_data` から `_const` 版に置き換える
  - Rust 側は `BufferRef::data` が `_const` 版を使い、`BufferRefMut::data_mut` / `BufferS16RefMut::data_mut` で書き換えられるようにする
  - @melpon
- [CHANGE] `AudioTransportRef` / `AudioTransportRefMut` にライフタイムを付け、`AudioTransportPtr` を追加する
  - 2 型は `AudioTransport` の借用に縛られ、同じオブジェクトへの可変ハンドルを 2 本作れなくなる
  - C++ 側の ADM が所有する transport をハンドラが保持する用途のために、ライフタイムを持たない `AudioTransportPtr` を追加する
  - `AudioDeviceModuleHandler::register_audio_callback` は `Option<AudioTransportPtr>` を受け取る
  - @melpon
- [CHANGE] `RtpEncodingParameters::scalability_mode` の戻り値を `Option<Result<String>>` から `Result<Option<String>>` に変更する
  - 未設定は `Ok(None)`、UTF-8 への変換失敗は `Err` で表す
  - @melpon
- [CHANGE] `AudioDeviceModuleHandler` の要求を `Send + Sync` から `Send` に変更し、各メソッドを `&mut self` にする
  - libwebrtc は ADM の公開メソッドを同時に呼び出さないため、`Sync` と `&self` は要求しない
  - `Mutex` などの内部可変性を用意しなくても、ハンドラが `&mut self` を通して状態を保持できる
  - @melpon
- [ADD] `RtpReceiver::stream_ids` を追加する
  - C API の `webrtc_RtpReceiverInterface_stream_ids` を追加し、受信器に関連付けられた Stream ID 群を複製して返す
  - `RtpReceiver::stream_ids` を追加し、所有権付きの `StringVector` で Stream ID 群を取得できるようにする
  - @voluntas
- [ADD] `MediaStreamTrack::state` を追加する
  - C API の `webrtc_MediaStreamTrackInterface_state` を追加し、トラック自体の生死を返す
  - `MediaStreamTrackState` を追加し、`MediaStreamTrack::state` で生死を取得できるようにする
  - @voluntas
- [ADD] `PeerConnectionRtcConfiguration::cpu_adaptation` / `set_cpu_adaptation` を追加する
  - C API の `webrtc_PeerConnectionInterface_RTCConfiguration_cpu_adaptation` / `set_cpu_adaptation` を追加し、libwebrtc のアクセサに委譲する
  - CPU アダプテーションの有効 / 無効を Rust SDK から設定できるようにする
  - @voluntas
- [ADD] libwebrtc のフィールドトライアルを指定できるようにする
  - `FieldTrials` / `EnvironmentFactory` / `FieldTrialsViewRef` を追加し、`Environment::field_trials` でフィールドトライアルを参照できるようにする
  - `FieldTrialsViewRef::is_disabled` を追加し、`webrtc::FieldTrialsView::IsDisabled` に対応する無効判定をできるようにする
  - `FieldTrialsViewRef::lookup` を追加し、`webrtc::FieldTrialsView::Lookup` に対応する設定値の取得をできるようにする
  - `Environment` を `Clone` に対応させ、`EnvironmentRef::to_owned` で借用から所有権を持つ `Environment` を作れるようにする
  - `PeerConnectionFactoryDependencies::set_env` を追加し、指定した `Environment` が `ConnectionContext` と `PeerConnectionFactory` に渡るようにする
  - `Error::InvalidFieldTrials` を追加する
  - @melpon
- [ADD] コンテナの要素を直接書き換える可変アクセサを追加する
  - `RtpEncodingParametersVector` / `RtpCodecCapabilityVector` / `RtpCodecCapabilityVectorRefMut` / `IceServerVector` / `IceServerVectorRefMut` / `VideoEncoderResolutionBitrateLimitsVectorRefMut` / `NaluInfoVector` / `StringVector` / `StringVectorRefMut` に `get_mut` を追加し、要素を組み立て直さずに書き換えられるようにする
  - `IceServerVector` / `IceServerVectorRefMut` / `NaluInfoVector` に `set` を追加し、要素を丸ごと差し替えられるようにする
  - `VideoFrameTypeVector` / `VideoFrameTypeVectorRefMut` に `set` を追加し、値型の要素を書き込めるようにする
  - `NaluInfoRefMut` と C API の `webrtc_VideoFrameType_vector_set_value` を追加する
  - @melpon
- [ADD] 参照カウントで実体を共有する公開型に `Clone` を実装する
  - `AudioTrack` / `AudioTrackSource` / `AudioDecoderFactory` / `AudioEncoderFactory` / `MediaStreamTrack` / `RtpSender` / `RtpReceiver` / `RtpTransceiver` / `DataChannel` / `DtlsTransport` / `PeerConnection` / `PeerConnectionFactory` / `ConnectionContext` / `EncodedImageBuffer` を `Clone` に対応させる
  - `Clone` は `scoped_refptr` と同じく参照カウントを増やし、同じ実体を指すハンドルを作る
  - @melpon
- [ADD] `PeerConnectionObserverHandler::on_signaling_change` を追加する
  - `SignalingState` で offer / answer の交換状態を購読できるようにする
  - @melpon
- [ADD] 外部で作成した `AudioDeviceModule` を Rust 側で取り込めるようにする
  - `AudioDeviceModule::from_refcounted_ptr` を追加し、所有権を持つ refcounted ポインタを `unsafe fn` で取り込めるようにする
  - 引数は `NonNull<ffi::webrtc_AudioDeviceModule_refcounted>` とし、null は型で排除する
  - 借用中のポインタを取り込む場合は、呼び出し側で `webrtc_AudioDeviceModule_AddRef` して参照 1 つ分の所有権を用意してから渡す
  - @voluntas
- [UPDATE] `Error` の表示メッセージを英語にする
  - 利用者に見えるエラーメッセージを英語に統一する
  - @melpon
- [UPDATE] libwebrtc m154 (m154.8037.4.1) に上げる
  - `api:field_trials` が含まれるようになり、`webrtc::FieldTrials` を利用できるようになった
  - Android の `ConnectionContext` 破棄順が原因で PeerConnectionFactory 破棄時にクラッシュする不具合が修正された
  - `android` ターゲットにも `android_audio_pause_resume.patch` と `android_audio_track_sink.patch` が適用されるようになり、成果物の `webrtc.jar` に `JavaAudioDeviceModule` の `pauseRecording` / `resumeRecording` と `AudioTrackSink` が含まれるようになった
  - @melpon, @voluntas
- [FIX] C の関数名が間違っていたのを修正する
  - `webrtc_AudioDecoderFactory_MakeAudioDecoder` → `webrtc_AudioDecoderFactory_Create`
  - `webrtc_AudioEncoderFactory_MakeAudioEncoder` → `webrtc_AudioEncoderFactory_Create`
  - @melpon

### misc

- [ADD] webrtc_c に `webrtc_TransformableFrameInterface` から `webrtc_TransformableVideoFrameInterface` への cast を追加する
  - `WEBRTC_DECLARE_CAST` / `WEBRTC_DECLARE_CAST_CONST` マクロで宣言し、C++ 側の `static_cast` でダウンキャストする
  - Rust 側の生のポインタキャストを削除する
  - `TransformableFrame` は `as_ptr` を `*const`、書き換え用の `as_mut_ptr` を `*mut` に分ける
  - @melpon
- [ADD] webrtc_c の refcounted ハンドルを const で扱えるようにする
  - `WEBRTC_DECLARE_REFCOUNTED` / `WEBRTC_DEFINE_REFCOUNTED` に `CType_refcounted_get_const` を追加し、const な `CType_refcounted*` から `const struct CType*` を取得できるようにする
  - Rust 側は const な refcounted ハンドル用に `ScopedRefConst` を追加し、`RTCStatsReport` をこれで保持する
  - `ScopedRefConst::from_raw` / `RTCStatsReport::from_refcounted_ptr` は `NonNull` ではなく `ConstNonNull` を受け取る
  - `RTCStatsReport` を受け取るコールバックから const を外すキャストが消える
  - @melpon
- [UPDATE] `rust-toolchain.toml` を追加し、ツールチェーンを MSRV と同じ 1.93 に揃える
  - ローカルと CI で常に MSRV (1.93) の `cargo` / `rustc` / `clippy` が使われるようになり、
    MSRV より新しい API や言語機能の使用を検出できる
  - MSRV の `cargo` は TOML 1.1 の複数行インラインテーブルを解釈できないため、
    examples の `Cargo.toml` の `rustls` 依存を 1 行のインラインテーブルに直す
  - @voluntas
- [UPDATE] 借用ハンドルが保持するポインタを非 null 型にする
  - `NonNull` は `*mut T` を扱う API しか持たないため、読み取り専用ポインタ用の `ConstNonNull` をクレート内部に追加する
  - `XxxRef` は `ConstNonNull`、`XxxRefMut` は `NonNull` を保持し、null でないことが型で分かるようにする
  - `XxxRef::from_raw` / `CxxStringRef::from_ptr` は `ConstNonNull`、`XxxRefMut::from_raw` は `NonNull` を受け取る
  - 借用ハンドルの `from_raw` / `from_ptr` は `unsafe fn` と `fn` が混在していたのを安全関数に統一する
  - @melpon
- [UPDATE] rustdoc の警告を修正する
  - `std::vector<T>` などをバッククォートで囲み、未解決だったドキュメントリンクを `crate::` 付きのパスにする
  - @melpon
- [UPDATE] webrtc_c の `CType_AddRef` / `CType_Release` の引数を `const struct CType*` にする
  - C++ 側の `AddRef()` / `Release()` が const メソッドであるため、C API 側の引数も const にする
  - 呼び出し側は非 const のポインタをそのまま渡せるため変更は不要
  - @melpon
- [UPDATE] webrtc_c の C API の入力引数に残っていた const 漏れを修正する
  - `webrtc_PeerConnectionInterface_CreateDataChannelOrError` / `webrtc_AudioCodecSpec_set_format` / `webrtc_RtpTransceiverInit_set_send_encodings` などの引数を `const struct ...*` にする
  - C++ 側が書き換える、または保持して非 const メソッドを呼ぶ引数は非 const のままとする
  - Rust 側の公開 API に変更はない
  - @melpon
- [UPDATE] webrtc_c の C API の const 性を libwebrtc の C++ シグネチャに合わせる
  - 読み取り専用の getter を `const struct ...* self` にし、引数の `const_cast` を全廃する
  - C++ 側が `const` 参照/ポインタで受ける引数を C API でも `const struct ...*` にする
  - Rust 側の公開 API に変更はない
  - @melpon
- [UPDATE] サンプルとテストで PeerConnectionFactory の worker thread に network thread を使う
  - `PeerConnectionFactoryDependencies::set_worker_thread` に network thread を渡す
  - C / C++ の whip / whep サンプルから専用 worker thread の生成を削除する
  - @melpon
- [UPDATE] whip / whep サンプルを借用ハンドルの分割に追従させる
  - `PeerConnectionRtcConfiguration::servers_mut` / `RtpTransceiverInit::stream_ids_mut` / `RtpCodec::parameters_mut` を使って書き換える
  - @melpon
- [UPDATE] optional 値 (has / value) 方式のヘルパーを C API の値の種類ごとに揃える
  - `has` を読んで `Option` に変換する部分を private な `get_optional` / `set_optional` に集約し、値の種類ごとのヘルパーをその薄いラッパーにする
  - スカラー用を `get_optional_scalar` / `set_optional_scalar`、2 値用を `get_optional_scalar2` / `set_optional_scalar2` にリネームし、C オブジェクト用の `get_optional_object` / `set_optional_object`、生ポインタ用の `get_optional_ptr` / `set_optional_ptr`、ポインタ + 長さ用の `get_optional_slice` / `set_optional_slice` を追加する
  - `webrtc_c` の optional を `int has` + `const T*` に統一し、値を直接渡していた `webrtc_TransformableFrameInterface_SetCaptureTime` / `webrtc_VideoFrameBuilder_set_presentation_timestamp_us` / `webrtc_VideoFrameBuilder_set_reference_time_us` を `const int64_t*` にする
  - optional の getter の `has` 引数を `out_has` に揃え、`webrtc_VideoFrame_color_space` が `has == 0` のときに値の出力先を書き換えないようにする (挙動は変更しない)
  - `src/api/*.rs` と `src/rtc_base/logging.rs` に散っていた手動実装を各ヘルパーの呼び出しに置き換える (挙動は変更しない)
  - @melpon
- [UPDATE] webrtc_c の `api/environment.h` を `api/environment/environment.h` / `api/environment/environment_factory.h` / `api/field_trials.h` / `api/field_trials_view.h` に分割する
  - 追加する型が増えたため、元の C++ ファイルのパスに合わせて分割する
  - @melpon
- [UPDATE] `src/lib.rs` の compile_fail doctest の説明を更新する
  - 用途を限定した `unsafe fn` を公開する例外を反映する
  - @voluntas

## 0.154.0

**リリース日**: 2026-09-10

- [UPDATE] libwebrtc m154 (m154.8037.1.1) に上げる
  - @voluntas

## 0.153.1

**リリース日**: 2026-09-10

- [FIX] libwebrtc m153 (m153.8010.0.1) に上げる
  - @voluntas

## 0.153.0

**リリース日**: 2026-09-10

- [UPDATE] libwebrtc m153 (m153.8010.0.1) に上げる
  - @voluntas

## 0.152.1

**リリース日**: 2026-09-10

- [CHANGE] `VideoEncoderFactory` / `VideoDecoderFactory` の Handler trait を必須化する
  - `VideoEncoderFactoryHandler` / `VideoDecoderFactoryHandler` の `get_supported_formats` / `create` をデフォルト実装から必須メソッドへ変更し、実装漏れをコンパイルエラーで検知できるようにする
  - libwebrtc の `webrtc::VideoEncoderFactory` / `webrtc::VideoDecoderFactory` が純粋仮想関数で両メソッドの実装を要求するのに合わせる
  - @melpon
- [CHANGE] libwebrtc 側で std::move により消費される `deps` を `&mut` から値渡しに変更する
  - `PeerConnectionFactory::create_modular` / `create_modular_with_context` / `PeerConnection::create` の `deps` 引数を値渡しに変更する
  - @melpon
- [CHANGE] ログ初期化 API を `webrtc::LoggingConfig` の C ラッパー経由に変更する
  - C API の `webrtc_LogMessage_InitializeLogging` を `int severity` 引数から `struct webrtc_LoggingConfig*` 引数に変更し、`webrtc_LoggingConfig` 型 (new / delete / setter / getter) を追加する
  - `webrtc_LogMessage_LogTimestamps` / `webrtc_LogMessage_LogThreads` を削除し、`log_timestamp` / `log_thread` フィールドに統合する
  - Rust API の `log::initialize_logging` を `log::Severity` 引数から `log::LoggingConfig` 引数に変更し、`log::enable_timestamps` / `log::enable_threads` を削除する
  - @melpon
- [CHANGE] `create_audio_source` に `AudioOptions` 引数を追加する
  - C API に `webrtc_AudioOptions` 型 (new / delete / 各 std::optional フィールドの getter / setter) を追加し、`webrtc_PeerConnectionFactoryInterface_CreateAudioSource` に `options` 引数を追加する
  - エコーキャンセル / 自動ゲインコントロール / ノイズサプレッション / ハイパスフィルタ / ステレオスワップ / 受信側 jitter buffer の設定と取得を可能にする
  - 未設定のフィールドは従来どおり WebRtcVoiceEngine のデフォルト設定が適用される
  - @melpon
- [CHANGE] ScopedRef 系の内部機構を pub(crate) 化する
  - `ScopedRef` / `RefCountedHandle` / `ScopedRef::from_raw` を外部公開 API から外し、参照カウント管理の内部機構として限定する
  - `RTCStatsReport::from_refcounted_ptr` も pub(crate) 化する
  - @melpon
- [CHANGE] `webrtc_Thread_SleepMs` の戻り値型を変更する
  - C API の `webrtc_Thread_SleepMs` を `void` から `int` (0/1) に変更し、libwebrtc の `webrtc::Thread::SleepMs()` がスリープのシグナル中断で返す `bool` を呼び出し側へ伝達する
  - Rust API の `Thread::sleep_ms` を `()` から `bool` に変更し、FFI の戻り値 `int` を `!= 0` で `bool` に変換する
  - @melpon
- [CHANGE] `Thread::blocking_call` に `R: Default` 境界を追加する
  - `webrtc_Thread_BlockingCall_r` を非 void テンプレから void 版 `BlockingCall` に変更し、functor 未実行時に確定した `nullptr` を返すようにする
  - `nullptr` は未実行を一意に表すため、停止中スレッドでは `R::default()` を返し、未初期化ポインタの `Box::from_raw` による UB を回避する
  - @melpon
- [ADD] 音声コーデックのユーザー実装を注入するための API を追加する
  - `AudioCodecType` を追加し、SDP コーデック名 (`opus` / `ISAC` / `G722` / `PCMA` / `PCMU`) と `webrtc::AudioEncoder::CodecType` の生値 (`from_raw` / `to_raw`) との相互変換を提供する
  - `SdpAudioFormat` / `SdpAudioFormatRef` / `AudioCodecInfo` / `AudioCodecSpec` を追加する
  - handler の引数・戻り値として表面化する公開型 (`AudioCodecPairId` / `AudioEncoderEncodedInfo` / `AudioEncoderAnaStats` / `AudioEncoderApplication` / `AudioSpeechType` / `AudioEncoderFactoryOptions` / `Buffer` / `BufferRef` / `BufferS16Ref`) と、長さ不明バッファ向けの `RawBufferWriter` を追加する
  - `webrtc::BitrateAllocationUpdate` の C ラッパー `BitrateAllocationUpdate` を追加し、`OnReceivedUplinkAllocation` にフル struct を渡す
  - `webrtc::AudioEncoder::EncodedInfoLeaf` と `redundant` の C ラッパーを追加し、冗長符号化を表現できるようにする
  - `AudioEncoderFactory::new_with_handler` と `AudioEncoderFactoryHandler` (`get_supported_encoders` / `query_audio_encoder` / `create`) を追加する
  - `AudioDecoderFactory::new_with_handler` と `AudioDecoderFactoryHandler` (`get_supported_decoders` / `is_supported_decoder` / `create`) を追加する
  - `AudioEncoder` / `AudioEncoderHandler` を追加し、`webrtc::AudioEncoder` の純仮想・仮想関数 (非推奨を除く) を転送する
  - `AudioDecoder` / `AudioDecoderHandler` を追加し、`webrtc::AudioDecoder` の純仮想・仮想関数 (非推奨を除く) を転送する
  - `AudioEncoderFactory::get_supported_encoders` / `create`、`AudioDecoderFactory::get_supported_decoders` / `create` / `is_supported_decoder` を追加する
  - @melpon
- [ADD] video 系 enum の生値変換 (`from_raw` / `to_raw`) を公開する
  - video: `VideoCodecType` / `VideoFrameBufferKind` / `VideoRotation` / `VideoFrameType` / `VideoCodecStatus` の `from_raw` / `to_raw` を `pub(crate)` から `pub` に変更する
  - @melpon
- [ADD] `webrtc_Thread_Quit` を追加する
  - C API の `webrtc_Thread_Quit` を追加し、libwebrtc の `webrtc::Thread::Quit()` を公開する
  - `Thread::quit` を追加し、メッセージループを stop せずに停止できるようにする
  - @melpon
- [ADD] カスタム `LogSink` を設定可能にする
  - `log::LogSink` / `log::LogSinkHandler` / `log::LogLineRef` を追加し、`log::LoggingConfig::add_sink` でアプリケーション独自のログ出力先を登録できるようにする
  - C API に `webrtc_LogSink_new` / `webrtc_LoggingConfig_AddSink` と `webrtc_LogLineRef` の各アクセサを追加する
  - @melpon
- [UPDATE] 読み取り専用引数と共有ハンドル型レシーバの borrow を実体に合わせて変更する
  - 読み取り専用の `config` / `options` / `init` を `&mut` から `&` に変更する (`PeerConnection::create` / `set_configuration` / `create_offer` / `create_answer` / `create_data_channel` / `add_transceiver` / `add_transceiver_with_track`)
  - 共有ハンドル型レシーバを `&mut self` から `&self` に変更する (`PeerConnection::add_ice_candidate` / `set_configuration` / `PeerConnectionFactory::set_options` / `VideoTrack::add_or_update_sink` / `remove_sink` / `AdaptedVideoTrackSource::adapt_frame` / `on_frame` / `AudioTrack::add_sink` / `remove_sink` / `DataChannel::register_observer`)
  - @melpon
- [UPDATE] libwebrtc m152 (m152.7977.0.3) に上げる
  - @voluntas
- [FIX] `get_stats` のコールバック未発火時に user_data の Box がリークする問題を修正する
  - C 側の `RTCStatsCollectorCallbackImpl` にデストラクタを追加し、コールバック未発火のまま C++ オブジェクトが破棄される場合に `OnDestroy` を呼ぶようにする
  - Rust 側の回収を `OnDestroy` に一元化し、`OnStatsDelivered` は `&mut` 参照 + `Option::take()` による実行に変更する
  - @melpon
- [FIX] `convert_to_i420` が ARGB / BGRA 入力の必要長を検証せず libyuv が短いバッファをオーバーリードする問題を修正する
  - ARGB / BGRA 入力について crop オフセット込みの必要長 (`src_width * 4` の stride で `(crop_y + abs(crop_height))` 行 × `(crop_x + crop_width) * 4` バイト) を検証し、不足時は `false` を返すようにする
  - MJPG 入力は libyuv 側の検証に委ねるため対象外とする
  - @melpon
- [FIX] `convert_to_i420` が負の `crop_height` (垂直フリップ) 指定時に常に失敗する問題を修正する
  - dst 側の行数検証と chroma サイズ計算が負値のままだったため `false` が返っていたのを、`abs(crop_height)` で検証するように修正し、負値でも libyuv の垂直フリップ変換を実行できるようにする
  - @melpon
- [FIX] `DataChannelObserver` の `on_message` が空メッセージ受信時に null ポインタを `slice::from_raw_parts` へ渡して UB になる問題を修正する
  - C++ 側の空 `CopyOnWriteBuffer::data()` は `nullptr` を返し得るため、ポインタが null または長さ 0 の場合は空スライスへ置き換えてからハンドラへ渡すようにする
  - @melpon
- [FIX] C ラッパーが release ビルドでも abort する `RTC_CHECK` を `assert` に変更する
  - `webrtc_PeerConnectionDependencies_set_proxy` の `RTC_CHECK(nm != nullptr)` / `RTC_CHECK(sf != nullptr)` を `assert` に変更し、デバッグビルドのみ契約違反を検出するようにする (release では null をそのまま libwebrtc へ渡す)
  - @melpon
- [FIX] `set_implementation_name` が `CxxString` を消費 (move) してしまう所有権バグを修正する
  - `DecoderInfo` / `EncoderInfo` の `set_implementation_name` が C 側の `std_string_unique` を move 消費していたのを、`const struct std_string*` を受け取ってコピーのみ行うように変更し、呼び出し側の `CxxString` を無効化しないようにする
  - @melpon
- [FIX] ObjC ビデオコーデックファクトリの二重リテインによるメモリリークを修正する
  - macOS / iOS の `.mm` を `-fobjc-arc` で ARC 化し、`RTCDefaultVideoEncoderFactory` / `RTCDefaultVideoDecoderFactory` の `new` / `release` のリテイン収支を +1 / -1 に揃える
  - `build.rs` の bindgen 入力に `objc.h` を追加し、ObjC の参照カウントを検証するテストを追加する
  - @melpon

### misc

- [UPDATE] 内部向けの共通ヘルパー実装を `src/helper/` に集約する
  - `src/non_null.rs` / `src/handler.rs` / `src/ref_count.rs` と `src/api/optional.rs` / `src/api/out_param.rs` を `src/helper/` 配下へ移動し、内部向けヘルパーの所在を揃える (挙動は変更しない)
  - @melpon
- [UPDATE] observer / callback の登録・破棄の骨格を共通ヘルパーにまとめる
  - `src/handler.rs` に `HandlerState` / `create_with_handler` / `destroy_handler` を追加し、コールバック型ハンドラ 19 型の登録・破棄と stats コールバックの破棄を置き換えて挙動を維持する
  - @melpon
- [UPDATE] FFI の optional 値 (has / value) 方式を持つ getter/setter のボイラープレートを共通ヘルパーにまとめる
  - `src/api/optional.rs` に `get_optional` / `get_optional_bool` / `set_optional` / `set_optional_bool` を追加し、`RtpCodec` / `RtpEncodingParameters` / `TransformableFrame` / `VideoFrameMetadata` / `VideoEncoderEncoderInfo` / `VideoFrame` / `AudioOptions` の該当アクセサを置き換えて挙動を維持する
  - @melpon
- [UPDATE] C API が返す null チェック済みポインタのコンストラクタを共通ヘルパーにまとめる
  - `src/non_null.rs` に `expect_non_null` / `expect_non_null_with_cleanup` を追加し、`NonNull::new(...).expect(...)` の定型と match + panic パターンを置き換えて挙動と panic メッセージの意味を維持する
  - @melpon
- [UPDATE] FFI の out 引数と out_error のボイラープレートを共通ヘルパーにまとめる
  - `src/api/out_param.rs` に `call_with_out` / `call_with_out_and_error` / `call_with_return_and_error` を追加し、`PeerConnectionFactory` / `PeerConnection` / `SessionDescriptionInterface` / `IceCandidate` / `SdpParseError` の該当メソッドを置き換えて挙動を維持する
  - `Error::NullPointer` のカスタムメッセージと `Error::RtcError` / `Error::SdpParseError` への変換を共通化し、表記ゆれ (`returned null`) を解消する
  - @melpon
- [UPDATE] テストの panic / assert メッセージを日本語に統一する
  - `src/tests.rs` に残っていた英語の `.expect` / `assert!` メッセージを周囲のテストと同じ日本語表記へ揃える (挙動は変更しない)
  - @melpon
- [UPDATE] 冗長な `#[allow]` を排除し、必要なものは `#[expect]` へ置き換える
  - dead_code が発火しない `pub struct` / 使用済み `as_ptr` の `#[allow(dead_code)]` は削除し、それ以外の `#[allow]` は `#[expect]` へ置き換える (挙動は変更しない)
  - @melpon
- [UPDATE] C ラッパーの `*_unique` 直接キャストを `*_unique_get` 経由に統一する
  - `webrtc_PeerConnectionInterface_IceServer_set_tls_client_identity` で行っていた `reinterpret_cast<webrtc::SSLIdentity*>` を `webrtc_SSLIdentity_unique_get` 経由に変更し、他箇所 (e.g. `webrtc_SSLCertificateVerifier_unique_get`) と揃える (挙動は変更しない)
  - @melpon
- [UPDATE] `extern const int` 定数定義の `WEBRTC_EXPORT` 欠落を補完する
  - `webrtc_PeerConnectionInterface` の状態・ポリシー定数と `webrtc_AudioDeviceModule` のデバイス種別定数計 17 箇所の定義に `WEBRTC_EXPORT` (シンボル可視性) を付与し、同一ブロック内の他定義と揃える (挙動は変更しない)
  - @melpon
- [UPDATE] C ラッパーに残っていた境界チェックを Rust 側へ移す
  - `webrtc_VideoEncoder_EncoderInfo_get_fps_allocation` / `webrtc_SSLCertChain_Get` の境界チェックを削除し、`VideoEncoder::EncoderInfo::fps_allocation` に固定配列サイズ (`kMaxSpatialLayers`) の境界検証を追加する (`SSLCertChain::get` は既に検証済み)
  - @melpon

## 0.152.0

**リリース日**: 2026-08-25

- [CHANGE] `Thread::blocking_call` に `F: Send + 'static` 境界を追加する
  - クロージャが別スレッドで実行され得るため `Send` を、FFI 越しに消費されるため `'static` を要求する
  - @melpon
- [CHANGE] Rust API の `Thread::start()` を `bool` を返すように変更する
  - C API の戻り値型を `void` から `int` (0/1) に変更し、`webrtc::Thread::Start()` の成否を Rust API 側へ伝達する
  - @melpon
- [CHANGE] 定数アクセサを `constants` モジュールに集約する
  - `no_temporal_idx` 等の特殊値と配列サイズ定数のアクセサを `shiguredo_webrtc::constants::` に移動する
  - `VideoCodec::max_simulcast_streams` 等の型の関連関数を削除する
  - 固定配列サイズの定数を C ラッパーからエクスポートし、Rust API として公開する
  - @melpon
- [CHANGE] VP9 配列アクセッサの index 境界チェックを追加する
  - `GofInfoVP9` / `RTPVideoHeaderVP9` の index 付き getter を `Option` を返すように変更し、境界を超える index では `None` を返すようにする
  - index 付き setter と count 系 setter に `assert!` による境界チェックを追加する
  - `VideoCodec::set_number_of_simulcast_streams` に境界チェックを追加する
  - @melpon
- [CHANGE] `DegradationPreference::Disabled` を `MaintainFramerateAndResolution` に変名する
  - libwebrtc の `webrtc::DegradationPreference` は `MAINTAIN_FRAMERATE_AND_RESOLUTION` が本名で `DISABLED` は削除予定の互換エイリアスであるため、命名を本流に揃える
  - C ラッパーの定数を `webrtc_DegradationPreference_MAINTAIN_FRAMERATE_AND_RESOLUTION` に改名する
  - @melpon
- [ADD] WebRTC Encoded Transform (フレーム変換) に対応する
  - `FrameTransformerInterface` / `TransformableFrameInterface` / `TransformableVideoFrameInterface` の C ラッパーと、Rust API として `FrameTransformer` / `FrameTransformerHandler` / `TransformableFrame` / `TransformableVideoFrame` / `TransformableFrameDirection` / `RtpTimestampInfo` を追加する
  - `RtpSender::set_frame_transformer` / `RtpReceiver::set_frame_transformer` を追加する
  - フレームのメタデータとキャプチャ時間の書き換え (`set_metadata` / `set_capture_time` / `can_set_capture_time`) を追加する
  - `TransformableVideoFrame` を `Deref` 対応にして base メソッドへの委譲を削減する
  - @melpon
- [ADD] VideoFrameMetadata を完全移植する
  - `rotation` / `content_type` / `decode_target_indications` / `csrcs` / `rtp_video_header_codec_specifics` の getter / setter を追加する
  - `RTPVideoHeaderVP8` / `RTPVideoHeaderVP9` / `RTPVideoHeaderH264` と `RTPVideoHeaderCodecSpecifics` (std::variant) の C ラッパーと Rust API を追加する
  - `GofInfoVP9` / `NaluInfo` / `NaluInfoRef` / `NaluInfoVector` を追加する
  - `VideoContentType` / `DecodeTargetIndication` / `H264PacketizationType` を追加する
  - `VideoFrameMetadata` と codec specifics 群に `Clone` / `Debug` を追加する
  - @melpon
- [UPDATE] libwebrtc m152 (m152.7977.0.2) に上げる
  - @melpon
- [FIX] webrtc のログ出力が 4096 文字以上だと切り詰められるのを修正する
  - @melpon
- [FIX] ログレベルの設定が無効になっている問題を修正する
  - `webrtc_LogMessage_LogToDebug` を削除し、`webrtc_LogMessage_InitializeLogging` で `LoggingConfig` を設定する libwebrtc の新 API に移行する
  - `log::log_to_debug` を `log::initialize_logging` に置き換える
  - @voluntas

### misc

- [UPDATE] observer / sink を登録したまま drop してはならない仕様を各 API の Rustdoc に明記する
  - `DataChannel` / `DtlsTransport` の `register_observer` / `unregister_observer`、`VideoTrack` の `add_or_update_sink` / `remove_sink`、`AudioTrack` の `add_sink` / `remove_sink`、`PeerConnection::create` に drop 順序とスレッド制約を記載する
  - @melpon

## 0.151.0

**リリース日**: 2026-08-10

- [CHANGE] MSRV (rust-version) を 1.93 に上げる
  - @voluntas
- [UPDATE] libwebrtc m151 (m151.7922.0.0) に上げる
  - @voluntas

## 0.150.3

**リリース日**: 2026-07-20

- [ADD] Ubuntu 26.04 LTS (x86_64 / armv8) に対応する
  - @voluntas
- [ADD] libwebrtc のデバッグビルドに対応する
  - `debug-build` feature を追加し、環境変数 `WEBRTC_BUILD_ROOT` でローカルの webrtc-build 成果物を指定できるようにする
  - @melpon
- [UPDATE] libwebrtc m150 (m150.7871.3.1) に上げる
  - @voluntas

## 0.150.2

**リリース日**: 2026-06-23

- [ADD] libyuv の `i420_rotate` API を追加する
  - @melpon
- [UPDATE] libwebrtc m150 (m150.7871.2.1) に上げる
  - @voluntas

### misc

- [UPDATE] `src/libyuv.rs` の `#[allow(clippy::too_many_arguments)]` を `#[expect(clippy::too_many_arguments)]` に揃える
  - @melpon
- [UPDATE] `src/tests.rs` の libyuv 関連テストを `tests/test_libyuv.rs` に分離する
  - @melpon

## 0.150.1

**リリース日**: 2026-06-12

- [ADD] libyuv の `mjpg_to_i420` / `mjpg_to_nv12` / `mjpg_size` / `convert_to_i420` API を追加する
  - C API `libyuv_MJPGToI420` / `libyuv_MJPGToNV12` / `libyuv_MJPGSize` / `libyuv_ConvertToI420` と FourCC `libyuv_FOURCC_MJPG` を追加し、Rust API から MJPEG 変換・サイズ取得・汎用変換を利用できるようにする
  - `LibyuvFourcc` に `Mjpg` バリアントを追加する
  - @melpon
- [CHANGE] webrtc_c のエラー伝達方法を out パラメータ方式に統一する
  - webrtc_RtpTransceiverInterface_SetCodecPreferences と webrtc_RtpSenderInterface_SetParameters の戻り値型を webrtc_RTCError_unique* から void に変更し、out_rtc_error 引数を追加する
  - @melpon

### misc

- [UPDATE] peer_connection_interface.cc の out パラメータデリファレンス前に assert を追加する
  - @melpon

## 0.150.0

**リリース日**: 2026-06-09

- [CHANGE] std_string_size の戻り値型を int から size_t に変更する
  - 2 GiB を超える文字列で値が破綻する問題の根本解決
  - Rust ラッパー側の len() も usize をそのまま返すように追従
  - @melpon
- [CHANGE] random_string の引数型を i32 から usize に変更する
  - webrtc_CreateRandomString の C API 引数型 (size_t) と一致させる
  - @melpon
- [CHANGE] WEBRTC_DEFINE_VECTOR 系マクロの _new /_resize のサイズ引数型を int から size_t に変更する
  - 負値による符号拡張で C++ 例外が C 境界を越える問題を型レベルで防止する
  - Rust ラッパー側の new 引数も i32 → usize に変更する
  - @melpon
- [UPDATE] libwebrtc m150 (m150.7871.0.0) に上げる
  - EncodedImageCallback に追加された純粋仮想メソッド OnFrameDropped に追従する
  - @voluntas

### misc

- [FIX] webrtc_c の new webrtc::RTCError を std::make_unique + release() に修正する
  - @melpon
- [FIX] peer_connection_interface.cc の _refcounted 直接キャストを_refcounted_get() 経由にする
  - @melpon
- [UPDATE] objc_NSString_release の冗長な null チェックを削除する
  - CFBridgingRelease は null 安全であり、objc_NSError_release と実装パターンを揃える
  - @melpon
- [CHANGE] webrtc_c の C API における null チェック方針を統一する
  - C → C++ 方向: null はそのまま渡し、防御的 null チェックを削除。デリファレンス直前に assert を追加
  - C++ → C 方向: null を正しく伝えるための null チェックは維持
  - Cbs 構造体: 関数ポインタを null 非許容とし、ディスパッチ時の null チェックを削除し無条件呼び出しに統一
  - @melpon
- [UPDATE] objc_NSString_release の冗長な null チェックを削除する
  - CFBridgingRelease は null 安全であり、objc_NSError_release と実装パターンを揃える
  - @melpon
- [FIX] peer_connection_interface.cc の _refcounted 直接キャストを_refcounted_get() 経由にする
  - @melpon

## 0.149.0

**リリース日**: 2026-06-04

- [UPDATE] libwebrtc m149 (m149.7827.5.0) に上げる
  - @voluntas

## 0.148.1

**リリース日**: 2026-06-04

- [UPDATE] libwebrtc m148 (m148.7778.12.0) に上げる
  - @voluntas

### misc

- [UPDATE] build.rs の Cargo.toml パースを TOML v1.1.0 で行うようにする
  - @voluntas
- [UPDATE] examples/whip と examples/whep の `shiguredo_http11` を 2026.6 に上げる
  - @voluntas
- [ADD] iOS / macOS arm64 の既存 prebuilt アーカイブから `libwebrtc_c.xcframework` を生成して GitHub Release へ配置するスクリプト `scripts/package_apple_xcframework.sh` を追加する
  - `release.yml` に `build-prebuilt-apple-xcframework` ジョブを追加し、タグリリース時に自動生成とアップロードを実行する
  - @zztkm

## 0.148.0

**リリース日**: 2026-05-16

- [UPDATE] libwebrtc m148 (m148.7778.7.0) に上げる
  - @voluntas

### misc

- [UPDATE] examples/whip と examples/whep の `shiguredo_http11` を 2026.4 に上げる
  - 2026.4 系での API 変更 (`Request::new` / `header` / `encode` が `Result` を返す、`Response::body` フィールドが private 化され `body_bytes()` 経由に) に追従する
  - @voluntas
- [UPDATE] examples/whip と examples/whep の `rustls-platform-verifier` を 0.7 に上げる
  - @voluntas

## 0.147.2

**リリース日**: 2026-04-22

- [UPDATE] libwebrtc m147 (m147.7727.11.0) に上げる
  - @voluntas

## 0.147.1

**リリース日**: 2026-04-20

- [ADD] `PeerConnectionRtcConfiguration` に `always_negotiate_data_channels` オプションを追加する
  - C API `webrtc_PeerConnectionInterface_RTCConfiguration_set_always_negotiate_data_channels` を追加する
  - Rust API `PeerConnectionRtcConfiguration::set_always_negotiate_data_channels` を追加する
  - @voluntas
- [ADD] `src` 配下のほぼ全ての構造体に `Send` 実装を追加し、`impl` の定義順を統一する
  - `struct` / `unsafe impl Send` / `unsafe impl Sync` / `impl X` / `impl Trait for X` の順序に揃える
  - @melpon
- [CHANGE] `thread_sleep_ms()` を `Thread::sleep_ms()` にする
  - @melpon
- [CHANGE] `VideoEncoderFactoryHandler` / `VideoDecoderFactoryHandler` の create 戻り値の型を変更する
  - `VideoEncoderFactoryHandler::create` の戻り値を `Option<VideoEncoder>` に変更する
  - `VideoDecoderFactoryHandler::create` の戻り値を `Option<VideoDecoder>` に変更する
  - @melpon
- [ADD] `modules/video_coding/codecs/interface/common_constants.h` の値を C API / Rust API で公開する
  - C API `webrtc_kNoPictureId` / `webrtc_kNoTl0PicIdx` / `webrtc_kNoTemporalIdx` / `webrtc_kNoKeyIdx` を追加する
  - Rust API `no_picture_id` / `no_tl0_pic_idx` / `no_temporal_idx` / `no_key_idx` を追加する
  - @melpon
- [ADD] `I420Buffer` / `NV12Buffer` に stride 指定生成と連続領域参照 API を追加する
  - C API `webrtc_I420Buffer_CreateWithStrides` / `webrtc_NV12Buffer_CreateWithStrides` を追加し、Rust API `new_with_strides` を利用できるようにする
  - Rust API `data` / `data_mut` を追加し、YUV プレーン全体を連続メモリとして扱えるようにする
  - @melpon
- [ADD] libyuv の `i420_copy` / `nv12_copy` API を追加する
  - C API `libyuv_I420Copy` / `libyuv_NV12Copy` を追加し、Rust API `i420_copy` / `nv12_copy` を利用できるようにする
  - @melpon
- [ADD] `SimulcastEncoderAdapter` の C API / Rust API を追加する
  - C API `webrtc_SimulcastEncoderAdapter_new` と `webrtc_SimulcastEncoderAdapter_cast_to_webrtc_VideoEncoder` を追加する
  - Rust API `SimulcastEncoderAdapter::new` / `SimulcastEncoderAdapter::cast_to_video_encoder` を追加する
  - @melpon
- [ADD] `VideoCodecRef` と `VideoFrame` の可変 API を追加する
  - C API `webrtc_SimulcastStream*` を追加し、`webrtc_VideoCodec_simulcast_stream_at` と simulcast stream の getter/setter で `webrtc::SimulcastStream` を読み書きできるようにする
  - C API `webrtc_VideoCodec_copy` を追加し、`webrtc::VideoCodec` をコピーできるようにする
  - Rust API `VideoCodec` 所有型と `VideoCodecRef::to_owned` を追加し、`VideoCodecRef` のコピー編集を可能にする
  - Rust API `SimulcastStreamRef` と `VideoCodecRef` の setter 群を追加する
  - `VideoFrame::set_video_frame_buffer` を追加し、既存 frame の buffer 差し替えを可能にする
  - @melpon

### misc

- [UPDATE] prebuilt パッケージに `LICENSE` と `THIRD_PARTY_LICENSES.md` を同梱する
  - @melpon
- [ADD] `skills/` 配下に shiguredo_webrtc と libwebrtc_c の skill を追加する
  - @voluntas

## 0.147.0

**リリース日**: 2026-04-02

- [UPDATE] libwebrtc m147 (m147.7727.10.0) に上げる
  - @voluntas

## 0.146.3

**リリース日**: 2026-04-02

- [CHANGE] `VideoFrame` の生成 API を `VideoFrameBuffer` ベースに変更する
  - `VideoFrameBuffer` / `VideoFrameBufferHandler` を追加し、Rust 実装の native バッファを `kNative` として扱えるようにする
  - `VideoFrameBufferKind` と `VideoFrameBuffer::kind` / `VideoFrameBufferHandler::kind` を追加し、バッファ種別を Rust 側で扱えるようにする
  - `VideoFrameBuffer::crop_and_scale` / `VideoFrameBuffer::scale` と `VideoFrameBufferHandler::crop_and_scale` を追加し、Rust 側で `CropAndScale` / `Scale` を利用できるようにする
  - C API `webrtc_VideoFrameBuffer_get_user_data` と `webrtc_VideoFrameBuffer_cast_to_webrtc_I420Buffer` / `webrtc_VideoFrameBuffer_cast_to_webrtc_NV12Buffer` を追加する
  - Rust 側で `VideoFrameBuffer::as_native_ref` / `VideoFrameBuffer::as_native_mut` / `VideoFrameBuffer::as_i420` / `VideoFrameBuffer::as_nv12` を追加する
  - `VideoFrame::from_i420` を削除し、`VideoFrame::from_buffer` を追加する
  - `VideoFrame::buffer` / `VideoFrameRef::buffer` の戻り値を `VideoFrameBuffer` に変更する
  - @melpon
- [CHANGE] `VideoFrame` の生成 API を builder 必須に変更する
  - `VideoFrame::from_buffer` を削除し、`VideoFrame::builder(&VideoFrameBuffer)` を追加する
  - C API `webrtc_VideoFrame_Create` を削除し、`webrtc_VideoFrameBuilder_*` 経由の生成に統一する
  - `VideoFrameBuilder` を追加し、`set_video_frame_buffer` を持たない C++ `VideoFrame::Builder` 準拠の setter を提供する
  - `VideoFrameUpdateRect` を C API 経由の独立クラスとして追加し、builder / getter と連携できるようにする
  - C API の `webrtc_VideoFrameBuilder` / `webrtc_VideoFrame_UpdateRect` の所有を `*_unique` ベースへ統一する
  - `webrtc_VideoRotation_*` の C API 定義を `video_frame` から `video_rotation` へ分離する
  - `ColorSpace` を追加し、`new` と `AsString` を Rust API から利用できるようにする
  - `VideoFrame` / `VideoFrameRef` に `id` / `ntp_time_ms` / `presentation_timestamp` / `reference_time` / `rotation` / `color_space` / `update_rect` / `is_repeat_frame` getter を追加する
  - @melpon
- [CHANGE] `libyuv` 変換 API を平面スライス中心に変更する
  - `convert_from_i420` / `i420_to_nv12` / `abgr_to_i420` / `nv12_to_i420` / `yuy2_to_i420` の出力を `&mut [u8]` と `dst_stride_*` 引数で受ける形式に変更する
  - `convert_from_i420` / `i420_to_nv12` / `abgr_to_i420` / `nv12_to_i420` / `yuy2_to_i420` の戻り値を `bool` に変更する
  - 各変換 API の引数順を libyuv の C API と 1 対 1 になるように統一する
  - @melpon
- [UPDATE] libwebrtc m146 (m146.7680.6.0) に上げる
  - @voluntas
- [ADD] `NV12Buffer` と関連バッファ API を追加する
  - `NV12Buffer` を追加し、`y_data` / `uv_data` の参照と `crop_and_scale_from` を利用できるようにする
  - `NV12Buffer` から `VideoFrameBuffer` への変換と `kind == Nv12` の取り扱いを追加する
  - `I420Buffer` / `NV12Buffer` の C API と Rust API から、4:2:0 の chroma 解像度を切り上げ半分で取得できるようにする
  - `I420Buffer::planes_mut` と `NV12Buffer::planes_mut` を追加し、複数プレーンを同時に可変借用できるようにする
  - `u_data` / `v_data` / `uv_data` の平面長計算を `chroma_height` 利用へ統一する
  - @melpon
- [ADD] `VideoFrame` の複製 API を追加する
  - C API `webrtc_VideoFrame_copy` を追加する
  - Rust 側で `VideoFrame: Clone` と `VideoFrameRef::to_owned` を追加する
  - @melpon
- [ADD] Apple 向け ObjC ビデオファクトリの API を追加する
  - C API `webrtc_objc_RTCDefaultVideoEncoderFactory_new` / `webrtc_objc_RTCVideoEncoderFactory_release` / `webrtc_ObjCToNativeVideoEncoderFactory` を追加する
  - C API `webrtc_objc_RTCDefaultVideoDecoderFactory_new` / `webrtc_objc_RTCVideoDecoderFactory_release` / `webrtc_ObjCToNativeVideoDecoderFactory` を追加する
  - Rust API `VideoEncoderFactory::from_objc_default` / `VideoDecoderFactory::from_objc_default` を追加する
  - macOS / iOS で Objective-C++ 実装を有効化し、非 Apple では `nullptr` / no-op のスタブを返すようにする
  - @melpon
- [ADD] Android 向けビデオファクトリの API を追加する
  - C API `jni_JNIEnv_GetMethodID` / `jni_JNIEnv_NewObjectA` / `webrtc_GetClass` / `webrtc_JavaToNativeVideoEncoderFactory` / `webrtc_JavaToNativeVideoDecoderFactory` を追加する
  - Rust API `VideoEncoderFactory::from_android_default` / `VideoDecoderFactory::from_android_default` を追加する
  - @melpon
- [ADD] `SdpVideoFormat` の codec 判定と fuzzy match API を追加する
  - C API `webrtc_FuzzyMatchSdpVideoFormat` / `webrtc_SdpVideoFormat_IsSameCodec` を追加する
  - Rust API `fuzzy_match_sdp_video_format` / `SdpVideoFormat::is_same_codec` を追加する
  - @melpon
- [ADD] `RtpEncodingParameters` に `bitrate_priority` / `network_priority` / `request_key_frame` / `num_temporal_layers` を追加する
  - C API に `webrtc_RtpEncodingParameters_*`（上記 4 フィールド用）と `webrtc_Priority_*` / `webrtc_kDefaultBitratePriority` を追加する
  - Rust API に `Priority` / `default_bitrate_priority` と上記フィールドの getter / setter を追加する
  - @voluntas, @melpon
- [ADD] `MediaStreamInterface` と `CreateLocalMediaStream` の C API / Rust API を追加する
  - C API `webrtc_MediaStreamInterface_*` と `webrtc_PeerConnectionFactoryInterface_CreateLocalMediaStream` を追加する
  - Rust API `MediaStream` と `PeerConnectionFactory::create_local_media_stream` を追加する
  - `MediaStream` の `audio_tracks` / `video_tracks` / `find_*` / `add_*` / `remove_*` を追加する
  - @melpon
- [UPDATE] prebuilt アーカイブに C ヘッダーと Android 用 `webrtc.jar` を同梱する
  - `webrtc/src` 配下の `*.h` を `include/` 配下に同梱する
  - Android のアーカイブには `jar/webrtc.jar` も同梱する
  - @melpon
- [FIX] Apple 向け static library バンドル時に Objective-C カテゴリ実装メンバーを集約して、利用者へ `-ObjC` フラグを要求しないようにする
  - @melpon

## 0.146.2

**リリース日**: 2026-03-27

- [ADD] `PeerConnectionFactory::get_rtp_receiver_capabilities` を追加する
  - @voluntas
- [UPDATE] iOS / Android 向け CMake プラットフォーム値を Cargo.toml から取得する
  - `CMAKE_OSX_DEPLOYMENT_TARGET` と `ANDROID_PLATFORM` の固定値を `package.metadata.build-config` に移動する
  - @melpon
- [ADD] Android `source-build` 時に Android NDK の自動セットアップを追加する
  - `ANDROID_NDK_HOME` / `ANDROID_NDK` が未設定または無効な場合に `target/android-sdk` へ Command-line Tools と NDK を自動インストールする
  - Command-line Tools / NDK のバージョンを `package.metadata.build-config` から指定可能にする
  - @melpon
- [ADD] `PeerConnection::remove_track` を追加する
  - `PeerConnectionInterface::RemoveTrackOrError` の C API / Rust バインディングを追加する
  - @voluntas
- [ADD] `RtpSender::set_track` を追加する
  - `RtpSenderInterface::SetTrack` の C API / Rust バインディングを追加する
  - @voluntas
- [ADD] `VideoEncoder::EncoderInfo` の全フィールドと関連型 API を追加する
  - `QpThresholds` / `ScalingSettings` / `ResolutionBitrateLimits` / `Resolution` を追加する
  - `ToString` / `GetEncoderBitrateLimitsForResolution` を追加する
  - `fps_allocation` / `preferred_pixel_formats` / optional フィールド操作を追加する
  - @melpon
- [ADD] Android / iOS のネイティブ API 呼び出しを 1 対 1 の C API として追加する
  - Android は `jvm` ラッパー (`webrtc_jni_*`) と `jni_export` ラッパー (`jni_*`) を分離し、`libwebrtc` の公開経路を維持する
  - iOS は `objc.{h,mm}` で標準ライブラリの関数と定数の C API を追加する
  - `webrtc_InitClassLoader` / `webrtc_CreateJavaAudioDeviceModule` を追加する
  - `webrtc_objc_RTCAudioSession*` / `webrtc_objc_RTCAudioSessionConfiguration*` の C API を追加する
  - @melpon
- [CHANGE] AudioDeviceModule の `AudioParameters` / `Stats` C API を C++ の opaque API に変更する
  - `webrtc_AudioParameters` / `webrtc_AudioDeviceModule_Stats` の公開 field を廃止する
  - `GetPlayoutAudioParameters` / `GetRecordAudioParameters` / `GetStats` callback の out 引数を `*_unique**` に変更する
  - `webrtc_AudioDeviceModule_GetStats` の out 引数を `webrtc_AudioDeviceModule_Stats_unique**` に変更する
  - Rust の `AudioDeviceModuleHandler` で `get_playout_audio_parameters` / `get_record_audio_parameters` を out 引数で受ける形式に変更する
  - Rust 型名 `AudioDeviceModuleAudioParameters` を `AudioParameters` に変更する
  - @melpon
- [CHANGE] 公開 handler trait の `impl ... for ()` を削除する
  - `src` / `src/rtc_base` の公開 handler trait 15 箇所から `impl ... for ()` を削除する
  - `src/tests.rs` の `Box::new(())` をテスト専用 `NoopHandler` へ置換する
  - @melpon

## 0.146.1

**リリース日**: 2026-03-24

- [ADD] `PeerConnection::close` を追加する
  - @voluntas
- [ADD] `DtlsTransport` / `DtlsTransportObserver` / `DtlsTransportState` を追加する
  - @voluntas
- [ADD] `PeerConnection::lookup_dtls_transport_by_mid` を追加する
  - `DtlsTransport` のインスタンスを取得するために必要
  - @voluntas
- [UPDATE] libwebrtc m146 (m146.7680.3.1) に上げる
  - @voluntas
- [ADD] `AudioSinkHandler` / `AudioSink` を追加する
  - @voluntas
- [ADD] `AudioTrack` に `add_sink()` / `remove_sink()` を追加する
  - @voluntas
- [ADD] `MediaStreamTrack` に `cast_to_audio_track()` を追加する
  - @voluntas
- [ADD] トラックの有効/無効を制御する `MediaStreamTrack::enabled` / `MediaStreamTrack::set_enabled` を追加する
  - @voluntas
- [ADD] `IceServer::urls_len` を追加する
  - @melpon
- [ADD] Windows に対応する
  - @melpon

## 0.146.0

**リリース日**: 2026-03-15

- [CHANGE] VideoEncoder / VideoDecoder の API を handler と 1 対 1 に統一する
  - `VideoEncoder::init_encode` / `encode` / `set_rates` を handler と同じ引数に統一する
  - `VideoDecoder::configure` / `decode` を handler と同じ引数に統一する
  - `VideoEncoder::init_encode()` / `VideoEncoder::set_rates()` / `VideoDecoder::configure()` の 0 引数 API を削除する
  - `webrtc_GetDefaultVideoFormats` と `get_default_video_formats` を削除し、`webrtc-c` の独自 convenience API をなくす
  - @melpon
- [CHANGE] VideoEncoder / VideoDecoder / factory の callback API を handler trait 形式に変更する
  - `VideoEncoderHandler` / `VideoDecoderHandler` / `VideoEncoderFactoryHandler` / `VideoDecoderFactoryHandler` / `VideoEncoderEncodedImageCallbackHandler` を追加する
  - `new_with_callbacks` を `new_with_handler` に変更する
  - `VideoDecoderDecodedImageCallbackPtr` を追加し、decode 完了 callback 登録の受け取り型を `Option<VideoDecoderDecodedImageCallbackPtr>` に統一する
  - @melpon
- [CHANGE] ほぼ全ての callback API を handler trait 形式に統一する
  - `VideoSink` / `DataChannelObserver` / `PeerConnectionObserver` / `CreateSessionDescriptionObserver` / `SetLocalDescriptionObserver` / `SetRemoteDescriptionObserver` / `AudioTransport` / `AudioDeviceModule` を対象にする
  - `*Builder` / `*Callbacks` / closure 直渡し `new(...)` を削除する
  - `PeerConnection::get_stats(FnOnce)` は変更しない
  - @melpon
- [CHANGE] libyuv 変換 API 名を libyuv と 1 対 1 に統一する
  - `i420_to_argb` を削除し、`convert_from_i420` と `LibyuvFourcc` を追加する
  - `i420_to_nv12` を追加する
  - @melpon
- [ADD] TURN 用 HTTP Proxy 設定 API を追加する
  - `PeerConnectionDependencies::set_proxy(...)` を追加する
  - `NetworkManagerRef` / `PacketSocketFactoryRef` を追加する
  - `ConnectionContext` を追加する
  - `PeerConnectionFactory::create_modular_with_context(...)` を追加する
  - `ConnectionContext::default_network_manager()` / `default_socket_factory()` を追加する
  - @melpon
- [ADD] `SdpVideoFormat` の parameters / scalability modes を扱う API を追加する
  - `ScalabilityMode` 型を追加する
  - `SdpVideoFormat::new_with_parameters` と `SdpVideoFormat::scalability_modes` を追加する
  - `SdpVideoFormatRef::scalability_modes` を追加する
  - @melpon
- [ADD] `VideoCodecType` の文字列変換 API を追加する
  - `VideoCodecType::as_str`
  - `TryFrom<&str> for VideoCodecType`
  - `FromStr for VideoCodecType`
  - @melpon
- [UPDATE] libwebrtc m146 (m146.7680.0.0) に上げる
  - @voluntas
- [UPDATE] cmake の代わりに shiguredo_cmake を利用する
  - @melpon
- [ADD] `version()` 関数を追加する
  - @voluntas
- [ADD] PeerConnectionObserverHandler に `on_standardized_ice_connection_change` / `on_ice_gathering_change` / `on_ice_candidate_error` コールバックを追加する
  - `IceConnectionState` / `IceGatheringState` / `IceCandidateError` 型を追加する
  - @voluntas
- [ADD] DtlsTransportInterface と PeerConnection の ICE/DTLS 関連 C API を追加する
  - @voluntas
- [ADD] TLS 証明書検証向け C API / Rust API を追加する
  - `TlsCertPolicy` と `IceServer::set_tls_cert_policy` を追加する
  - `SSLCertificateRef` / `SSLCertChainRef` と `SSLCertificateVerifier` を追加する
  - `PeerConnectionDependencies::set_tls_cert_verifier` を追加する
  - @melpon @voluntas

### misc

- [ADD] prebuilt リリース時に SHA256 チェックサムファイルを生成する
  - @voluntas
- [ADD] prebuilt ダウンロード時に SHA256 チェックサムを検証する
  - @voluntas
- [UPDATE] prebuilt ダウンロードに rustls / flate2 / tar クレートの代わりに curl + tar コマンドを利用する
  - @voluntas
- [UPDATE] ci.yml を main ブランチとタグでは実行しないようにする
  - @voluntas

## 0.145.2

**リリース日**: 2026-02-26

- [CHANGE] Ubuntu 24.04 LTS arm64 / Ubuntu 22.04 LTS arm64 / Raspberry Pi OS arm64 のクロスコンパイルに対応する
  - @voluntas
- [CHANGE] 状態を変更するメソッドのレシーバーを `&mut self` に統一する
  - `set_*` / `add_*` / `push*` / `init*` / `encode*` / `decode*` などの API を対象にする
  - サンプルとテストの呼び出し側も `mut` 前提へ更新する
  - @melpon
- [UPDATE] video codec 関連 API のモジュール構成を整理する
  - `video_codec_common.rs` / `video_encoder.rs` / `video_decoder.rs` に分割する
  - `EncodedImage` 系、`VideoFrame` 系、`SdpVideoFormat` 系などの共通型を `video_codec_common.rs` に集約する
  - @melpon
- [UPDATE] audio API のモジュール構成を整理する
  - `AudioDeviceModule` / `AudioTransport` 実装を `audio_device_module.rs` へ分離する
  - @melpon
- [UPDATE] `Xxx` / `XxxRef` の API 一貫性を改善する
  - 公開操作メソッド名を揃え、`Xxx` 側は `XxxRef` へ委譲する
  - `Xxx` と `XxxRef` の定義位置を隣接化する
  - @melpon
- [CHANGE] `VideoEncoderFactory` / `VideoDecoderFactory` の `create` を `Ref` 受け取りに統一し、`create_from_ref` を削除する
  - @melpon
- [CHANGE] `RtpCodecCapabilityVector` / `RtpCodecCapabilityVectorRef` の `push` / `set` を `Ref` 受け取りに統一する
  - `push_ref` を削除する
  - @melpon
- [CHANGE] `SdpVideoFormat` の `is_equal` を所有型 API に統一する
  - `SdpVideoFormat::is_equal(SdpVideoFormatRef)` に変更する
  - `SdpVideoFormatRef::is_equal` を削除する
  - @melpon
- [CHANGE] `SdpVideoFormat` の複製経路を C++ 側 copy API に統一する
  - C API `webrtc_SdpVideoFormat_copy` を追加する
  - Rust 側で `SdpVideoFormat: Clone` と `SdpVideoFormatRef::to_owned` を追加する
  - @melpon
- [CHANGE] `VideoFrame` 生成 API を `from_i420` に統一する
  - `VideoFrame::from_i420(buffer, timestamp_us, timestamp_rtp)` に変更する
  - `VideoFrame::from_i420_with_timestamp_rtp` を削除する
  - C API を `webrtc_VideoFrame_Create(buffer, rotation, timestamp_us, timestamp_rtp)` に統一する
  - `webrtc_VideoFrame_Create_with_timestamp_rtp` を削除する
  - @melpon
- [UPDATE] `user_data` の前提チェックを `assert!` に統一する
  - @melpon
- [ADD] リリース時に prebuilt `libwebrtc_c.a` と `bindings.rs` を GitHub Releases に配布し、`cargo build` 時に自動ダウンロードする
  - `--features source-build` でソースビルドに切り替え可能
  - @voluntas
- [ADD] `VideoEncoderFactory` / `VideoDecoderFactory` / `VideoEncoder` / `VideoDecoder` の C API / Rust API を追加する
  - callback 構造体ベースで Rust 実装を差し込めるようにする
  - @melpon
- [ADD] custom video codec factory 実装向けの C API / Rust API を追加する
  - `VideoDecoderDecodedImageCallbackRef::decoded`
  - `VideoEncoderFactory::get_supported_formats`
  - `VideoDecoderFactory::get_supported_formats`
  - `VideoEncoderFactory::create`
  - `VideoDecoderFactory::create`
  - `VideoFrame::rtp_timestamp`
  - `VideoFrameRef::rtp_timestamp`
  - `VideoFrame::from_i420(buffer, timestamp_us, timestamp_rtp)`
  - `I420Buffer::y_data_mut` / `u_data_mut` / `v_data_mut`
  - `SdpVideoFormatRef::as_ptr` (`pub(crate)`)
  - `VideoFrameRef::as_ptr` (`pub(crate)`)
  - callback / factory / timestamp / mutable plane の回帰テストを追加する
  - @melpon
- [ADD] `video_error_codes.h` に対応する `VideoCodecStatus` を追加する
  - `VideoEncoder` / `VideoDecoder` の戻り値を `i32` ではなく `VideoCodecStatus` で扱えるようにする
  - @melpon
- [FIX] `I420Buffer` の `width` / `height` 取得を C++ API 呼び出しへ変更する
  - Rust 側の `width` / `height` キャッシュ保持を廃止する
  - `webrtc_I420Buffer_width` / `webrtc_I420Buffer_height` を追加する
  - @melpon
- [FIX] callback の寿命管理を `OnDestroy` 方式へ統一する
  - `AudioTransport` / `VideoSink` / `DataChannelObserver` / `PeerConnectionObserver` / `CreateSessionDescriptionObserver` / `SetLocalDescriptionObserver` / `SetRemoteDescriptionObserver` を対象にする
  - C callback 構造体へ `OnDestroy` を追加し、`*_new` / `*_make_ref_counted` の `cbs` 引数を `const` 化する
  - @melpon

### misc

- [UPDATE] shiguredo_http11 を 2026.1.0 に上げる
  - @voluntas
- [UPDATE] README から未使用の `WEBRTC_C_LIB_PATH` 環境変数の記載を削除する
  - @melpon
- [UPDATE] CI のキャッシュ設定を調整する
  - @melpon

## 0.145.1

**リリース日**: 2026-02-17

- [ADD] Ubuntu 24.04 LTS arm64 / Ubuntu 22.04 LTS arm64 をサポート
  - @voluntas
- [ADD] `IceCandidate` と `PeerConnection::add_ice_candidate` の C API / Rust API を追加する
  - `IceCandidate::new`
  - `IceCandidate::sdp_mid`
  - `IceCandidate::sdp_mline_index`
  - `PeerConnection::add_ice_candidate`
  - @voluntas
- [ADD] `RtpParameters` と `RtpSender::get_parameters` / `set_parameters` の C API / Rust API を追加する
  - `RtpParameters`
  - `DegradationPreference`
  - `RtpSender::get_parameters`
  - `RtpSender::set_parameters`
  - `RtpEncodingParameters` の optional フィールド API を `out_has + ポインタ値` 方式に統一
  - @melpon

## 0.145.0

**リリース日**: 2026-02-12
