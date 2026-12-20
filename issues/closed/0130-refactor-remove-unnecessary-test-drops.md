# テストの不要な drop を削除する

- Created: 2026-12-20
- Completed: 2026-12-21
- Branch: feature/refactor-remove-unnecessary-test-drops
- Polished: {YYYY-MM-DD}

## 目的

`src/tests.rs` の明示的な `drop(...)` を、「テストの検証のため」と「破棄順序のため」のどちらかに由来するものだけに絞る。不要な `drop(...)` に加え、生成順序やスコープを変えれば削除できるものも削除し、各 `drop(...)` の意図を読み取りやすくする。

## 現状

`src/tests.rs` には 164 箇所の `drop(...)` がある (2026-12-20 時点)。大半は次のいずれかで必要である。

- `drop` 後の状態を検証している。例: `logging_sink_drop_releases_handler` の `drop(sink)`、`encoded_image_buffer_clone` の `drop(buffer)`
- `Thread::stop` より前に libwebrtc オブジェクトを破棄している。`network.stop()` / `signaling.stop()` を先に呼ぶと、`PeerConnectionFactory` や `PeerConnection` のデストラクタがスレッドへ投げる掃除タスクが実行されない

一方で、どちらの理由もない `drop(...)` がある。

- `peer_connection_observer_and_dependencies` の末尾の `drop(deps)` は、直後の検証がなく、関数末尾の自動 drop と同じ順序になる
- `audio_options_set_and_get_options` の 2 つの `drop(options)` は、`AudioOptions` がスレッドと無関係で、drop 後の検証もない
- `always_negotiate_data_channels_adds_data_section` 内の `create_offer_sdp` の `drop(obs)` と `drop(pc)` は、ヘルパー関数の末尾の自動 drop で足りる
- `frame_transformer_accepts_send_only_handler` の末尾の `drop(transformer)` は未使用警告を避けるためだけのもので、検証目的は型制約
- `create_audio_source_with_audio_options` と `create_audio_source_with_default_audio_options` の `drop(options)` は、スレッドと無関係な設定値
- `peer_connection_factory_dependencies_rejects_mismatched_network_thread` の panic 後の `drop(deps)` と `.stop()` は到達しない

また、スレッド停止前にオブジェクトを破棄するためだけの `drop(...)` のうち、テストの構造を変えれば削除できるものがある。テストは末尾で `network.stop()` / `signaling.stop()` を呼び、その後にローカル変数が自動 drop される。次のいずれかで、停止前に破棄する順序を維持したまま明示的な `drop` を削除できる。

- libwebrtc オブジェクトを内側のスコープで生成し、スコープを抜けてからスレッドを停止する
- `Thread` の `Drop` に停止を任せる。`Thread` を先に宣言しておけば、webrtc オブジェクトが自動 drop された後に `Thread` が drop され、libwebrtc の `Thread::~Thread` が `Stop()` を呼ぶ
- スコープや `Thread` の `Drop` に任せる形にした上で、変数の宣言順を逆順の自動 drop が要求される破棄順序と一致させる

## 設計方針

- `src/tests.rs` の各 `drop(...)` を次の 3 つに分類する
  - テストの検証のため: drop 後の状態を assert しているなど
  - 破棄順序のため: 生成順序やスコープの変更では解消できない
  - 不要: 上記のどちらにも該当しない
- 不要な `drop(...)` を削除する
- 破棄順序のための `drop(...)` は、生成順序やスコープを変えることで削除できるなら、その変更も行って削除する
- スレッドの停止そのものを検証しているテストでは、`stop()` とそのための `drop(...)` を残す
- drop 後の状態を確認する assert と、そのために必要なテスト途中の `drop(...)` は残す
- テストの検証内容、公開 API、C++ 側は変更しない

## 完了条件

- `src/tests.rs` の `drop(...)` が、「テストの検証のため」か「生成順序やスコープを変えても解消できない破棄順序のため」に限られている
- 上記の例の不要な `drop(...)` が削除されている
- 生成順序やスコープの変更で削除できる `drop(...)` が削除されている
- 必要なテストの検証が弱まっていない
- `cargo test --workspace --features source-build`、`cargo clippy --workspace --features source-build --all-targets -- -D warnings`、`cargo fmt --all -- --check` が成功する

## 解決方法

- `src/tests.rs` と `src/tests/helpers.rs` から、検証にも破棄順序にも必要のない `drop(...)` を削除した
- 破棄順序のためだけの `drop(...)` と `network.stop()` / `signaling.stop()` を削除し、`Thread` の `Drop` によるスレッド停止と自動 drop の順序で、libwebrtc オブジェクトがスレッド停止前に破棄されるようにした
- drop 後の状態を検証するための `drop(...)` と、スレッド停止そのものを検証するテストの処理は残した
- `CODEBASE.md` のコメント規約に従い、テストのコメントを現在のコードと検証内容だけを説明する内容に修正した
