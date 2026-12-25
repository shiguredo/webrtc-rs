# enum の数値変換 API を from_raw / to_raw に統一する

- Created: 2026-12-25
- Completed: 2026-12-25
- Branch: feature/change-unify-enum-raw-api
- Polished: {YYYY-MM-DD}

## 目的

C API の数値に対応する公開 enum の変換 API を `from_raw` / `to_raw` に統一する。現在は `from_int` / `to_int` と `from_raw` / `to_raw` が混在し、片方向の変換しか無い enum や、変換関数が public になっていない enum もある。enum ごとに名前と有無が異なると利用側が個別に対応する必要があり、新しい enum を追加するたびに同じ不整合が生まれる。すべての数値 enum に両方向の変換を public で備え、今後の enum 定義の規約を CODEBASE.md に明記する。

## 現状

クレートの公開 enum は 38 個あり、そのうち C API の整数値に対応するものは 35 個である。残りの `Error`、`RtpTimestampInfo`、`RTPVideoHeaderCodecSpecifics` は、エラー型または C++ の `std::variant` に対応する型で、整数 enum ではない。

現在の変換 API は次の状態で、名前と公開範囲が揃っていない。

- `from_int` / `to_int` が public の enum: `MediaType`、`SdpType`、`Priority`、`DegradationPreference`、`TlsCertPolicy`、`SignalingState`、`PeerConnectionState`、`IceConnectionState`、`IceGatheringState`、`Severity`
- `from_int` だけが public の enum: `DtlsTransportState`、`DataChannelState`、`MediaStreamTrackState`
- `to_int` だけが public の enum: `IceTransportsType`、`RtpTransceiverDirection`
- `from_int` が public、`to_int` が private の enum: `MediaSourceState`
- `to_int` が private だけの enum: `AudioDeviceModuleAudioLayer`
- `from_raw` / `to_raw` が public の enum: `AudioCodecType`、`AudioEncoderApplication`、`AudioSpeechType`、`VideoFrameBufferKind`、`VideoRotation`、`VideoFrameType`、`VideoCodecType`、`VideoCodecStatus`
- `from_raw` / `to_raw` が `pub(crate)` の enum: `VideoContentType`、`DecodeTargetIndication`、`H264PacketizationMode`、`H264PacketizationType`
- `from_raw` だけが public の enum: `TransformableFrameDirection`、`TransformableAudioFrameType`
- `from_raw` / `to_raw` が private の enum: `ScalabilityMode`、`VideoEncoderEncodedImageCallbackResultError`
- private の `as_raw` だけを持つ enum: `LibyuvFourcc`、`LibyuvRotationMode`

`VideoEncoderEncodedImageCallbackResultError` の `from_raw` は 0 / 1 を直接比較しており、未知の値を panic にしている。`LibyuvFourcc` の raw 値は `u32`、そのほかの enum の raw 値は `i32` である。

読み取り専用の enum に `to_raw` を作らないという判断が過去にあったが、利用側が enum の数値を扱う場合に `to_raw` が無いと値を取得できない。

## 設計方針

- C API の整数値に対応する公開 enum は、すべて `pub fn from_raw` と `pub fn to_raw` を持つ
- メソッド名は `from_raw` / `to_raw` に統一し、`from_int` / `to_int` は使わない
- `to_raw` の戻り値と `from_raw` の引数は、対応する C API の値の型に合わせる
  - 通常は `i32`
  - `LibyuvFourcc` は `u32`
- 未知値を保持する variant がある enum は、`from_raw` が `Self` を返し、未知値をその variant に保持する
  - 未知値の variant は通常 `Unknown(i32)` とする
  - `Unknown` という名前が既存の variant と重複する場合や、`Unknown` の意味が既存の値と紛らわしい場合は `Other(i32)` を使う
  - `to_raw` は未知値 variant が保持する値もそのまま返す
- 未知値を保持する variant が無い enum は、`from_raw` が `Option<Self>` を返し、未知の値は `None` にする
  - `ScalabilityMode`
  - `LibyuvFourcc`
  - `LibyuvRotationMode`
  - `VideoEncoderEncodedImageCallbackResultError`
  - `VideoEncoderEncodedImageCallbackResult::error` は `from_raw` が `None` を返した場合に、現行と同じ内容で panic する
- 変換関数はすべて public にする。`pub(crate)` や private の変換関数を public に上げ、片方向しか無い enum にもう片方向を追加する
- 数値は C API の定数から取得する。`VideoEncoderEncodedImageCallbackResultError` の 0 / 1 のリテラルは `ffi` の定数に置き換える
- `Error`、`RtpTimestampInfo`、`RTPVideoHeaderCodecSpecifics` は整数 enum ではないため対象外とする
- C++ オブジェクトのポインタを受け取る `from_raw`（借用ハンドルや所有権を受け取るラッパーのコンストラクタ）はこの規約の対象外とし、現在の可視性と契約を維持する
- `CODEBASE.md` の「Rust ラッパーの実装方針」に enum の raw 値変換の規約を追加する
  - 公開 enum の数値変換は `from_raw` / `to_raw` を使う
  - 両方向を public で定義する
  - 未知値を保持する variant の有無による `from_raw` の戻り値の違い
  - raw 値の型は C API の値の型に合わせる
  - 値は C API の定数から取得する
  - 整数 enum でない型と、ポインタを受け取る `from_raw` は対象外とする
- enum を追加するときは、その enum のすべての列挙子を variant として定義する規約を `CODEBASE.md` と `webrtc/RULES.md` に追加する
  - C API に列挙子の定数が公開されていない場合は、先に C API の定数を追加する
- `CHANGES.md` の `## develop` に `[CHANGE]` と `[ADD]` を記載する

## 完了条件

- 上記の 35 個の数値 enum すべてに `pub fn from_raw` と `pub fn to_raw` がある
- `from_int` / `to_int` という名前の enum 変換関数が残っていない
- `from_raw` / `to_raw` が `pub(crate)` または private のままの数値 enum が残っていない
- 未知値 variant を持つ enum で、未知値の `from_raw` と `to_raw` の往復が値を保持することをテストで確認している
- 未知値を保持する variant は `Unknown(i32)` に統一され、`Unknown` が既存の variant と紛らわしい場合のみ `Other(i32)` を使っている
- 未知値 variant を持たない enum で、未知値の `from_raw` が `None` を返すことをテストで確認している
- `LibyuvFourcc` の raw 値が `u32` で扱われることをテストで確認している
- `VideoEncoderEncodedImageCallbackResultError` のリテラル 0 / 1 が `ffi` 定数に置き換わっている
- 既存のテストが新しいメソッド名で動作する
- `CODEBASE.md` に enum の raw 値変換と enum 追加の規約が追加されている
- `webrtc/RULES.md` に C++ の enum のすべての列挙子を C API の定数として公開する規約が追加されている
- `CHANGES.md` の `## develop` に `[CHANGE]` と `[ADD]` が記載されている
- `cargo test --workspace --features source-build`、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`python3 webrtc/run.py format --check` が成功する

## 変更対象

- `src/api/frame_transformer.rs`、`src/api/video_codec_specifics.rs`、`src/api/rtp.rs`、`src/api/data_channel.rs`、`src/api/jsep.rs`、`src/api/media_types.rs`、`src/api/audio.rs`、`src/api/audio_device_module.rs`、`src/api/peer_connection.rs`、`src/api/video_codec_common.rs`、`src/api/video_encoder.rs`、`src/libyuv.rs`、`src/rtc_base/logging.rs`
- `src/tests.rs`
- `skills/shiguredo-webrtc/SKILL.md`
- `webrtc/RULES.md`
- `CODEBASE.md`
- `CHANGES.md`

## 関連 issue

- `0099-add-media-stream-track-state.md`
- `0124-add-transformable-audio-frame.md`
- `0128-add-audio-source-interface.md`

## 解決方法

- 35 個の数値 enum の変換 API を `pub fn from_raw` / `pub fn to_raw` に統一し、`from_int` / `to_int` を削除した
- 片方向しかなかった変換関数と、`pub(crate)` または private だった変換関数を public にした
- 未知値を保持する variant を `Unknown(i32)` に統一し、`Severity::Raw(i32)` を `Severity::Unknown(i32)` に改名した
- `VideoEncoderEncodedImageCallbackResultError` の 0 / 1 を `ffi` の定数に置き換え、未知の値は `from_raw` が `None` を返すようにした
- 未知値 variant の往復、`None` を返すこと、`LibyuvFourcc` の `u32` 扱い、`ffi` 定数との一致をテストで確認した
- `CODEBASE.md` と `webrtc/RULES.md` に enum の raw 値変換と、enum 追加時にすべての列挙子を移植する規約を追加した
- `CHANGES.md` の `## develop` に `[CHANGE]` と `[ADD]` を追加した
