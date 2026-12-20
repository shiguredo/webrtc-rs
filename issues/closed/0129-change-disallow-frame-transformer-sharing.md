# FrameTransformer の共有を禁止し FrameTransformerHandler の Sync 要求を外す

- Created: 2026-12-20
- Completed: 2026-12-20
- Branch: feature/change-disallow-frame-transformer-sharing
- Polished: {YYYY-MM-DD}

## 目的

`FrameTransformer` は 1 エンドポイントにだけ設定する契約だが、`set_frame_transformer` が `&FrameTransformer` を受け取るため、同じ実体を複数エンドポイントへ設定できてしまう。libwebrtc が前提にしているのは 1 エンドポイント内の複数 SSRC(simulcast) を 1 つの transformer が扱う形であり、複数エンドポイント間での共有ではない。共有を型で禁止し、共有を前提にした `FrameTransformerHandler` の `Sync` 要求を外す。

## 現状

- `src/api/rtp.rs` の `RtpSender::set_frame_transformer` と `RtpReceiver::set_frame_transformer` は `&FrameTransformer` を受け取る。`FrameTransformer` は `Clone` を持たない (`issues/closed/0111-add-clone-for-refcounted-wrappers.md`) が、参照を複数のエンドポイントへ渡せるため共有を型では防げない
- `src/api/frame_transformer.rs` の `FrameTransformerHandler` は `Send + Sync` を要求し、`transform` は `&self` で呼ばれる。この `Sync` 要求は「同一の `FrameTransformer` を複数の送受信ストリームで共有すると `transform` が並行に呼ばれ得る」ことを根拠にしている
- 同じ doc に「1 つの `FrameTransformer` は 1 エンドポイントにだけ設定すること」「複数エンドポイントで共有した場合のフレーム配送はサポートしない」と書かれており、契約と API が矛盾している
- `FrameTransformerCallbacks` の SSRC 非対応コールバックは単一の `Option` しかない。音声ストリームを 2 つのエンドポイントで共有すると、後から登録したコールバックで前の登録が上書きされる
- libwebrtc の `FrameTransformerInterface` は 1 エンドポイント内の複数 SSRC を 1 つの transformer で扱う前提で、`RegisterTransformedFrameCallback` と SSRC を取る `RegisterTransformedFrameSinkCallback` を持つ。音声の `RegisterTransformedFrameCallback` は SSRC を取らず、単一登録・単一解除なので、複数の音声ストリームを区別できない
- libwebrtc の `call/rtp_video_sender.cc` の `CreateRtpStreamSenders` は SSRC ごとに `RTPSenderVideo` を作り、同じ `frame_transformer` を渡す。`modules/rtp_rtcp/source/rtp_sender_video_frame_transformer_delegate.cc` の `Init` は SSRC を指定して `RegisterTransformedFrameSinkCallback` を呼ぶ
- libwebrtc の `pc/rtp_receiver.cc` の `ApplyFrameTransformer` も 1 つの transformer を複数の受信ストリームへ設定する
- 1 エンドポイント内では、libwebrtc の `FrameTransformerInterface` の登録・解除・`Transform` は同じタスクキュー上で実行される
  - 音声送信は `encoder_queue_` 上で登録・`Transform`・解除が行われる (`ChannelSend::SetEncoderToPacketizerFrameTransformer` / `ChannelSend::SendData`)
  - 音声受信は `network_thread_` 上、映像受信は `network_queue_` 上、映像送信は `network_thread_` 上で登録・`Transform`・解除が行われる (`Call::CreateVideoSendStream` / `Call::CreateVideoReceiveStream` の `RTC_DCHECK_RUN_ON(network_thread_)`、`RtpVideoSender::OnEncodedImage` など)
- したがって、エンドポイント間の共有を禁止すれば、`FrameTransformerHandlerState` の `FrameTransformerCallbacks` を保護する `Mutex` は不要になる
- リポジトリ内に同一の `FrameTransformer` を複数エンドポイントへ設定している利用例やテストはない

## 設計方針

- `RtpSender::set_frame_transformer` と `RtpReceiver::set_frame_transformer` の引数を `FrameTransformer` の値受け取りに変更する。`FrameTransformer` は `Clone` を持たないため、同じ transformer を複数エンドポイントへ設定できなくなる
- `FrameTransformerHandler` のスーパートレイトを `Send` のみにし、`Sync` 要求を外す
  - 1 エンドポイント内では libwebrtc がエンドポイントごとのタスクキュー上でハンドラの呼び出しを直列化することを前提にする
  - `FrameTransformerHandlerState` の `unsafe impl Send` / `unsafe impl Sync` と安全性コメントを、この前提に合わせて見直す
- `FrameTransformerHandlerState` の `callbacks` は 1 エンドポイント内では同じタスクキューからしかアクセスされないため、`Mutex` を削除し、単一スレッドからアクセスされることを前提にした内部可変性にする
- `FrameTransformerHandler` と `FrameTransformer` の doc から、共有を前提にした並行呼び出しと `Sync` 要求の説明を削除し、1 エンドポイント専用であることを明記する
  - 1 エンドポイント内の複数 SSRC(simulcast) は 1 つの transformer が扱う
- `src/tests.rs` の `set_frame_transformer` の呼び出しを値渡しに変更する
- `CHANGES.md` の `## develop` に `[CHANGE]` を追加する

## 完了条件

- `RtpSender::set_frame_transformer` と `RtpReceiver::set_frame_transformer` が `FrameTransformer` を値で受け取り、同じ transformer を複数エンドポイントへ設定できない
- `FrameTransformerHandler` が `Send` のみを要求し、`Sync` を要求しない
- `FrameTransformerHandler` と `FrameTransformer` の doc が 1 エンドポイント専用の契約と一致し、共有を前提にした記述が残っていない
- `FrameTransformerHandlerState` の `callbacks` を保護する `Mutex` が削除されている
- `src/tests.rs` に、`Sync` でないハンドラ (`Cell` などを持つ `Send` なハンドラ) を `FrameTransformer::new_with_handler` に渡せることを確認するテストを追加する
- 既存の `set_frame_transformer` を使うテスト (`audio_frame_transformer_receives_audio_frames`) が値渡しに追従し、成功する
- 既存の `frame_transformer_create_and_drop` が成功する
- `cargo test --workspace --features source-build`、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check`、`python3 webrtc/run.py format --check` が成功する
- `CHANGES.md` の `## develop` に `[CHANGE]` が記載されている

## 解決方法

- `RtpSender::set_frame_transformer` と `RtpReceiver::set_frame_transformer` が `FrameTransformer` を値で受け取るようにし、同じ transformer を複数のエンドポイントへ設定できないようにした
- `FrameTransformerHandler` のスーパートレイトを `Send` のみにし、`FrameTransformerHandlerState` の `callbacks` を `RefCell` に変更して `Mutex` を削除した
- `FrameTransformerHandler` と `FrameTransformer` の doc を 1 エンドポイント専用の契約に合わせて更新した
- `src/tests.rs` に `Sync` でないハンドラを `FrameTransformer::new_with_handler` に渡せることを確認するテストを追加し、`audio_frame_transformer_receives_audio_frames` を値受け取りに追従させた
- `CHANGES.md` の `## develop` に `[CHANGE]` を追加した
