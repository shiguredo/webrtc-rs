# FrameTransformer で変換後フレームを非同期に配送できるようにする

- Created: 2026-12-17
- Completed: 2026-12-20
- Branch: feature/add-async-transformed-frame-delivery
- Polished: {YYYY-MM-DD}

## 目的

libwebrtc の `webrtc::FrameTransformerInterface::Transform` は戻り値を持たず、変換後フレームは `webrtc::TransformedFrameCallback::OnTransformedFrame` で配送する。`OnTransformedFrame` は `Transform` の中で同期的に呼んでもよいし、別スレッドから後で呼んでもよい。

webrtc-rs の `FrameTransformerHandler::transform` は `Option<TransformableFrame>` を返す形でしか変換結果を返せず、`Transform` から戻った後に別スレッドで時間をかけて加工する用途に対応できない。`StartShortCircuiting` / `StopShortCircuiting` も公開していない。また、登録コールバックをハンドラへ公開せず、変換後フレームを配送するためのハンドルを `transform` に渡す形にする。

## 現状

- `src/api/frame_transformer.rs` の `FrameTransformerHandler::transform` は `Option<TransformableFrame>` を返し、`FrameTransformerHandlerState` の内部で `deliver_transformed_frame` を呼ぶ。ハンドラは配送先のコールバックを取得できない
- `src/api/frame_transformer.rs` の `FrameTransformerHandler` は `Send` のみを要求し、`transform` は `&self` で呼ばれる。1 エンドポイント内の変換は同じタスクキュー上で直列に実行される
- `webrtc/src/webrtc_c/api/frame_transformer_interface.h` は `RegisterTransformedFrameCallback` / `RegisterTransformedFrameSinkCallback` などの cbs と `webrtc_TransformedFrameCallback_OnTransformedFrame` を公開している
- `webrtc::TransformedFrameCallback` には `OnTransformedFrame` と `StartShortCircuiting` / `StopShortCircuiting` があるが、C ラッパーは `OnTransformedFrame` だけを公開している

## 設計方針

`webrtc_c` の追加は `webrtc/RULES.md` に従い、`webrtc::TransformedFrameCallback` のメソッドをそのまま写す。

- `webrtc_c/api/frame_transformer_interface.h` に `webrtc_TransformedFrameCallback_StartShortCircuiting` / `webrtc_TransformedFrameCallback_StopShortCircuiting` を追加する
- `FrameTransformerHandler::transform` の引数に配送ハンドルを追加し、戻り値をなくす
  - `fn transform(&self, frame: TransformableFrame, delivery: TransformedFrameDelivery);`
  - 同期変換は `transform` の中で `delivery.send(frame)` を呼ぶ
  - 非同期変換は `frame` と `delivery` を別スレッドへ移し、後から `delivery.send(frame)` を呼ぶ
- `TransformedFrameDelivery` は `Send + Sync + Clone` なハンドルとし、任意のスレッドから `send` / `start_short_circuiting` / `stop_short_circuiting` を呼べるようにする
  - `TransformedFrameDelivery` は `FrameTransformer` の生存期間中だけ利用すること
  - libwebrtc の `TransformedFrameCallback` の実装は、複数スレッドから `OnTransformedFrame` を呼ばれることを前提にロックまたはタスクキューで同期している
- ラッパーは `Transform` の呼び出し時に、フレームの SSRC に対応する登録済みコールバックを内部で解決し、`TransformedFrameDelivery` に保持させる
  - `RegisterTransformedFrameCallback` / `RegisterTransformedFrameSinkCallback` は `FrameTransformerHandler` の API に露出させず、ラッパー内部の実装に閉じる
  - ハンドラに登録コールバックを受け取るメソッドは追加しない
  - 配送先が未登録のフレームは `transform` を呼ばずに破棄する
- `src/tests.rs` の既存の `FrameTransformerHandler` 実装と `set_frame_transformer` 呼び出しを新しい API に追従させる
- `CHANGES.md` の `## develop` に `[CHANGE]` と `[ADD]` を記載する

## 完了条件

- `FrameTransformerHandler` が実装を要求するメソッドは `transform` だけで、`RegisterTransformedFrameCallback` / `RegisterTransformedFrameSinkCallback` に対応する登録メソッドはラッパー内部の実装に閉じている
- ハンドラが `transform` から戻った後に別スレッドから配送ハンドルでフレームを配送でき、配送先の libwebrtc コールバックへ届く
- `StartShortCircuiting` / `StopShortCircuiting` を配送ハンドルから呼べる
- `StartShortCircuiting` の後は `transform` が呼ばれなくなり、`StopShortCircuiting` の後は再び呼ばれることをテストで確認する
- 既存の `frame_transformer_create_and_drop`、`frame_transformer_accepts_send_only_handler`、`audio_frame_transformer_receives_audio_frames` が新しい API に追従して成功する
- `cargo test --workspace --features source-build`、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`python3 webrtc/run.py format --check` が成功する
- `CHANGES.md` の `## develop` に `[CHANGE]` と `[ADD]` が記載されている

## 解決方法

- `FrameTransformerHandler::transform` の引数に配送ハンドルを追加し、戻り値をなくした。ハンドラは `delivery.send(frame)` で変換後フレームを配送する
- `TransformedFrameDelivery` を追加し、`send` / `start_short_circuiting` / `stop_short_circuiting` を実装した。`Send + Sync + Clone` なハンドルとして複数スレッドから利用できる
- `FrameTransformer` は `Transform` ごとにフレームの SSRC に対応する登録済みコールバックを内部で解決し、配送ハンドルとしてハンドラへ渡す。`RegisterTransformedFrameCallback` / `RegisterTransformedFrameSinkCallback` は `FrameTransformerHandler` の API に公開しない
- webrtc_c に `webrtc_TransformedFrameCallback_StartShortCircuiting` / `webrtc_TransformedFrameCallback_StopShortCircuiting` を追加した
- `src/tests.rs` の既存テストを新しい API に追従させ、非同期配送と `StartShortCircuiting` / `StopShortCircuiting` を確認するテストを追加した。共通のテストセットアップは `src/tests/helpers.rs` に切り出し、他のテストの重複した description 操作も共通化した
- `CHANGES.md` の `## develop` に `[CHANGE]` と `[ADD]` を追加した
