# FrameTransformer で変換後フレームを非同期に配送できるようにする

- Created: 2026-12-17
- Completed: {YYYY-MM-DD}
- Branch: feature/add-async-transformed-frame-delivery
- Polished: {YYYY-MM-DD}

## 目的

libwebrtc の `webrtc::FrameTransformerInterface::Transform` はフレームの加工結果を `webrtc::TransformedFrameCallback::OnTransformedFrame` で配送する。`StartShortCircuiting` を呼ぶと、以降は `Transform` の戻り値ではなくコールバックで配送するモードになる。

webrtc-rs の `FrameTransformerHandler::transform` は戻り値で同期的に返す形しか無く、`Transform` から戻った後に別スレッドで時間をかけて加工する用途に対応できない。`StartShortCircuiting` も公開していない。

## 現状

- `webrtc/src/webrtc_c/api/frame_transformer_interface.h` は `RegisterTransformedFrameCallback` などの cbs と `webrtc_TransformedFrameCallback_OnTransformedFrame` を公開している
- `webrtc::TransformedFrameCallback` には `OnTransformedFrame` と `StartShortCircuiting` / `StopShortCircuiting` があるが、C ラッパーは `OnTransformedFrame` だけを公開している
- Rust の `FrameTransformerHandler::transform` は `Option<TransformableFrame>` を返し、`FrameTransformerHandlerState` の内部で `deliver_transformed_frame` を呼ぶ。ハンドラから `TransformedFrameCallback` へアクセスできない
- `FrameTransformerHandler` は `Send + Sync` で、`transform` は `&self` で呼ばれる

## 設計方針

`webrtc_c` の追加は `webrtc/RULES.md` に従い、`webrtc::TransformedFrameCallback` のメソッドをそのまま写す。

- `webrtc_c/api/frame_transformer_interface.h` に `webrtc_TransformedFrameCallback_StartShortCircuiting` / `webrtc_TransformedFrameCallback_StopShortCircuiting` を追加する
- Rust 側
  - 登録された `TransformedFrameCallback` を保持してハンドラへ渡せるようにする
  - `FrameTransformerHandler` に `fn register_transformed_frame_callback(&self, callback: TransformedFrameCallback)` のようなメソッドを追加し、既定実装を空にする
  - `TransformedFrameCallback` は `Send + Sync + Clone` なハンドルとし、`Transform` から戻った後に任意のスレッドから `on_transformed_frame` を呼べるようにする
  - `transform` の戻り値で配送する既存の方法は維持する
- `CHANGES.md` の `## develop` に `[ADD]` を記載する

## 完了条件

- ハンドラが `TransformedFrameCallback` を保持し、`transform` から戻った後に別スレッドからフレームを配送できる
- `StartShortCircuiting` / `StopShortCircuiting` を呼べる
- `src/tests.rs` に、変換後フレームを別スレッドから配送し、配送先の `TransformedFrameCallback` が呼ばれることを確認するテストを追加する
- 既存の `frame_transformer_create_and_drop` が通る
- `cargo test --workspace --features source-build`、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`python3 webrtc/run.py format --check` が成功する
- `CHANGES.md` の `## develop` に `[ADD]` が記載されている
