use super::*;
use crate::const_non_null::ConstNonNull;
use std::cell::Cell;
use std::mem::ManuallyDrop;
use std::ptr::NonNull;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicUsize, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};

mod helpers;
use helpers::{
    AudioInput, create_answer, create_offer, set_local_description, set_remote_description,
    with_connected_audio_peers_and_factory,
};

struct NoopHandler;

impl AudioDeviceModuleHandler for NoopHandler {}
impl PeerConnectionObserverHandler for NoopHandler {}
impl DtlsTransportObserverHandler for NoopHandler {}
impl CreateSessionDescriptionObserverHandler for NoopHandler {}
impl SetLocalDescriptionObserverHandler for NoopHandler {}
impl SetRemoteDescriptionObserverHandler for NoopHandler {}
impl VideoEncoderHandler for NoopHandler {}
impl VideoDecoderHandler for NoopHandler {}
impl AudioTransportHandler for NoopHandler {}

/// テスト中 Winsock の初期化を維持するためのガード。
struct WinsockGuard {
    /// Windows での Winsock の初期化。
    #[cfg(windows)]
    _initializer: WinsockInitializer,
}

/// libwebrtc がソケットを使えるよう、Windows では Winsock を初期化する。
///
/// Windows 以外では何もしない。返り値は破棄されるまで Winsock の初期化を維持する。
fn initialize_winsock() -> WinsockGuard {
    #[cfg(windows)]
    {
        let mut initializer = WinsockInitializer::new();
        assert_eq!(initializer.error(), 0, "WSAStartup に失敗しました");
        WinsockGuard {
            _initializer: initializer,
        }
    }
    #[cfg(not(windows))]
    {
        WinsockGuard {}
    }
}

/// テスト用の Dummy の ADM を生成する。
///
/// 返り値のメソッドは `thread` 上で実行される。
fn create_dummy_audio_device_module(thread: &Thread, env: &Environment) -> AudioDeviceModule {
    unsafe { AudioDeviceModule::new(thread, env, AudioDeviceModuleAudioLayer::Dummy) }
        .expect("AudioDeviceModule の生成に失敗しました")
}

/// Dummy の ADM を設定した `PeerConnectionFactoryDependencies` を生成する。
///
/// ADM は `network` 上で実行されるものを生成して設定する。
fn create_deps<'a>(
    network: &'a Thread,
    signaling: &'a Thread,
    env: &Environment,
) -> PeerConnectionFactoryDependencies<'a> {
    PeerConnectionFactoryDependencies::from_params(PeerConnectionFactoryDependenciesParams {
        network_thread: network,
        signaling_thread: signaling,
        adm: Some(create_dummy_audio_device_module(network, env)),
    })
}

#[test]
fn create_and_drop_environment() {
    let _env = Environment::new();
}

#[test]
fn field_trials_create_and_environment_field_trials() {
    // 正しいフィールドトライアル文字列はパースに成功する
    let field_trials = FieldTrials::new("WebRTC-Video-PerSsrcKeyframes/Enabled/")
        .expect("FieldTrials の生成に失敗しました");

    // 末尾の / がない文字列は不正なのでエラーになる
    assert!(
        matches!(
            FieldTrials::new("WebRTC-Video-PerSsrcKeyframes/Enabled"),
            Err(Error::InvalidFieldTrials(_))
        ),
        "不正なフィールドトライアル文字列がエラーになりません"
    );

    // EnvironmentFactory で生成した Environment ではフィールドトライアルが有効になる
    let mut factory = EnvironmentFactory::new();
    factory.set_field_trials(field_trials);
    let env = factory.create();
    assert!(
        env.field_trials()
            .is_enabled("WebRTC-Video-PerSsrcKeyframes"),
        "EnvironmentFactory で生成した Environment でフィールドトライアルが有効になっていません"
    );

    // EnvironmentFactory を drop しても、フィールドトライアルは Environment 側で保持される
    drop(factory);
    assert!(
        env.field_trials()
            .is_enabled("WebRTC-Video-PerSsrcKeyframes"),
        "EnvironmentFactory の drop 後にフィールドトライアルが無効になっています"
    );

    // コピーした Environment でもフィールドトライアルは有効で、元を drop しても使える
    let copied_env = env.clone();
    drop(env);
    assert!(
        copied_env
            .field_trials()
            .is_enabled("WebRTC-Video-PerSsrcKeyframes"),
        "コピーした Environment でフィールドトライアルが無効になっています"
    );

    // フィールドトライアルを指定していない Environment では無効になる
    let default_env = Environment::new();
    assert!(
        !default_env
            .field_trials()
            .is_enabled("WebRTC-Video-PerSsrcKeyframes"),
        "既定の Environment でフィールドトライアルが有効になっています"
    );
}

#[test]
fn field_trials_is_enabled_and_is_disabled_are_independent() {
    // 値が Enabled のキーは有効、値が Disabled のキーは無効になる
    let mut factory = EnvironmentFactory::new();
    factory.set_field_trials(
        FieldTrials::new(
            "Enabled-Trial/Enabled/Disabled-Trial/Disabled/Param-Trial/Enabled,offer:true/Other-Trial/42/",
        )
        .expect("FieldTrials の生成に失敗しました"),
    );
    let env = factory.create();
    let trials = env.field_trials();

    assert!(
        trials.is_enabled("Enabled-Trial"),
        "値が Enabled のキーが有効になっていません"
    );
    assert!(
        !trials.is_disabled("Enabled-Trial"),
        "値が Enabled のキーが無効になっています"
    );

    assert!(
        !trials.is_enabled("Disabled-Trial"),
        "値が Disabled のキーが有効になっています"
    );
    assert!(
        trials.is_disabled("Disabled-Trial"),
        "値が Disabled のキーが無効になっていません"
    );

    // 値が Enabled で始まる場合はパラメータが付いていても有効になる
    assert!(
        trials.is_enabled("Param-Trial"),
        "パラメータ付きの Enabled のキーが有効になっていません"
    );
    assert!(
        !trials.is_disabled("Param-Trial"),
        "パラメータ付きの Enabled のキーが無効になっています"
    );

    // 値が Enabled でも Disabled でもないキーは is_enabled と is_disabled の両方が false になる。
    // is_enabled の否定で is_disabled を代用できないことを確認する。
    assert!(
        !trials.is_enabled("Other-Trial"),
        "値が Enabled でも Disabled でもないキーが有効になっています"
    );
    assert!(
        !trials.is_disabled("Other-Trial"),
        "値が Enabled でも Disabled でもないキーが無効になっています"
    );

    // 設定されていないキーも両方が false になる
    assert!(
        !trials.is_enabled("Unknown-Trial"),
        "設定されていないキーが有効になっています"
    );
    assert!(
        !trials.is_disabled("Unknown-Trial"),
        "設定されていないキーが無効になっています"
    );
}

#[test]
fn field_trials_lookup_returns_value() {
    // 設定された値はパラメータも含めてそのまま取得できる
    let mut factory = EnvironmentFactory::new();
    factory.set_field_trials(
        FieldTrials::new("Param-Trial/Enabled,offer:true/Disabled-Trial/Disabled/")
            .expect("FieldTrials の生成に失敗しました"),
    );
    let env = factory.create();
    let trials = env.field_trials();

    // パラメータ付きの値もそのまま返る
    assert_eq!(
        trials.lookup("Param-Trial").expect("lookup に失敗しました"),
        "Enabled,offer:true",
        "パラメータ付きの値が取得できていません"
    );
    assert_eq!(
        trials
            .lookup("Disabled-Trial")
            .expect("lookup に失敗しました"),
        "Disabled",
        "値が取得できていません"
    );

    // 設定されていないキーは空文字列になる
    assert_eq!(
        trials
            .lookup("Unknown-Trial")
            .expect("lookup に失敗しました"),
        "",
        "設定されていないキーが空文字列になっていません"
    );

    // フィールドトライアルを指定していない Environment でも空文字列になる
    let default_env = Environment::new();
    assert_eq!(
        default_env
            .field_trials()
            .lookup("Param-Trial")
            .expect("lookup に失敗しました"),
        "",
        "既定の Environment のキーが空文字列になっていません"
    );
}

#[test]
fn environment_ref_to_owned_extends_lifetime() {
    // EnvironmentRef から所有権を持つ Environment を作り、借用元を drop した後も使えることを確認する
    let mut factory = EnvironmentFactory::new();
    factory.set_field_trials(
        FieldTrials::new("WebRTC-Video-PerSsrcKeyframes/Enabled/")
            .expect("FieldTrials の生成に失敗しました"),
    );
    let env = factory.create();
    let owned = env.as_ref().to_owned();
    drop(factory);
    drop(env);

    assert!(
        owned
            .field_trials()
            .is_enabled("WebRTC-Video-PerSsrcKeyframes"),
        "EnvironmentRef から作った Environment でフィールドトライアルが無効になっています"
    );
}

#[test]
fn audio_transport_ref_and_ptr_are_available() {
    // 借用ハンドルと、C++ 側が所有する transport を保持するための AudioTransportPtr が
    // 取得できることを確認する。借用ハンドルが所有型の借用に縛られること (所有者を drop した
    // あとに使えないこと) は型で保証されるため、ここでは検証しない。
    let mut transport = AudioTransport::new_with_handler(Box::new(NoopHandler));
    {
        let r = transport.as_ref();
        assert!(!r.as_ptr().is_null());
    }
    {
        let m = transport.as_mut();
        assert!(!m.as_mut_ptr().is_null());
        assert!(!m.as_ref().as_ptr().is_null());
    }
    // C++ 側の ADM が所有する transport はライフタイムを持たない Ptr で扱う。
    let m = transport.as_mut();
    let ptr = AudioTransportPtr::from_raw(
        NonNull::new(m.as_mut_ptr()).expect("BUG: AudioTransport が null です"),
    );
    assert!(!ptr.as_mut_ptr().is_null());
}

#[test]
fn const_non_null_null_is_none() {
    assert!(ConstNonNull::<u8>::new(std::ptr::null()).is_none());
}

#[test]
fn const_non_null_keeps_pointer() {
    let value = 42u8;
    let ptr = ConstNonNull::new(&value as *const u8).expect("BUG: 非 null のはずです");
    assert_eq!(unsafe { *ptr.as_ptr() }, 42);

    // NonNull からの変換でも同じポインタを指す。
    let mut value2 = 7u8;
    let non_null = NonNull::new(&mut value2 as *mut u8).expect("BUG: 非 null のはずです");
    let const_non_null = ConstNonNull::from(non_null);
    assert_eq!(const_non_null.as_ptr(), non_null.as_ptr() as *const u8);
    assert_eq!(unsafe { *const_non_null.as_ptr() }, 7);

    // Safety: value3 はこのスコープの間ずっと有効です。
    let value3 = 1u8;
    let unchecked = unsafe { ConstNonNull::new_unchecked(&value3 as *const u8) };
    assert_eq!(unsafe { *unchecked.as_ptr() }, 1);
}

#[test]
fn ref_mut_scalar_write_is_visible_from_owner() {
    // XxxRefMut の書き換えが所有型に反映されることを確認する。
    let mut parameters = RtpEncodingParameters::new();
    parameters.as_mut().set_rid("r0");
    assert_eq!(
        parameters.as_ref().rid().expect("rid の取得に失敗しました"),
        "r0"
    );
    parameters.as_mut().set_max_bitrate_bps(Some(1_000_000));
    assert_eq!(parameters.max_bitrate_bps(), Some(1_000_000));
}

#[test]
fn ref_mut_map_write_is_visible_from_owner() {
    // map を返す可変アクセサでも、書き換えが所有型に反映されることを確認する。
    let mut format = SdpVideoFormat::new("VP8");
    format.as_mut().parameters_mut().set("profile-id", "0");
    let parameters = format.as_ref().parameters();
    assert_eq!(parameters.len(), 1);
    assert!(
        parameters
            .iter()
            .any(|(k, v)| k == "profile-id" && v == "0")
    );
}

#[test]
fn codec_parameter_map_get_returns_value() {
    // キーを指定して値が取得できること、キーが存在しない場合は None になることを確認する。
    let mut format = SdpVideoFormat::new("VP8");
    {
        let mut parameters = format.parameters_mut();
        parameters.set("profile-id", "0");
        parameters.set("level", "3.1");
        parameters.set("empty", "");

        // 可変借用ラッパーからも値を取得できることを確認する。
        assert_eq!(
            parameters
                .get("level")
                .expect("level の取得に失敗しました")
                .to_string()
                .expect("level の変換に失敗しました"),
            "3.1"
        );

        // 値を上書きした後に、新しい値を取得できることを確認する。
        parameters.set("level", "4.0");
        assert_eq!(
            parameters
                .get("level")
                .expect("上書き後の level の取得に失敗しました")
                .to_string()
                .expect("上書き後の level の変換に失敗しました"),
            "4.0"
        );
    }

    // 読み取り専用の借用ラッパーからも値を取得できることを確認する。
    let parameters = format.as_ref().parameters();
    assert_eq!(
        parameters
            .get("profile-id")
            .expect("profile-id の取得に失敗しました")
            .to_string()
            .expect("profile-id の変換に失敗しました"),
        "0"
    );

    // 存在しないキーは None を返すことを確認する。
    assert!(parameters.get("missing").is_none());

    // 空文字列も存在するキーの値として取得できることを確認する。
    assert_eq!(
        parameters
            .get("empty")
            .expect("empty の取得に失敗しました")
            .to_string()
            .expect("empty の変換に失敗しました"),
        ""
    );
}

#[test]
fn ref_mut_vector_write_is_visible_from_owner() {
    // vector を返す可変アクセサでも、書き換えが所有型に反映されることを確認する。
    let mut vector = RtpCodecCapabilityVector::new(0);
    let capability = RtpCodecCapability::new();
    vector.as_mut().push(&capability.as_ref());
    assert_eq!(vector.len(), 1);
}

#[test]
fn ref_mut_forwarded_read_matches_ref() {
    // XxxRefMut の転送アクセサが as_ref() で得た XxxRef と同じ値を返すことを確認する。
    let mut capability = RtpCodecCapability::new();
    capability.set_name("opus");
    capability.set_clock_rate(Some(48_000));
    let m = capability.as_mut();
    let r = m.as_ref();
    assert_eq!(
        m.name().expect("name の取得に失敗しました"),
        r.name().expect("name の取得に失敗しました")
    );
    assert_eq!(m.clock_rate(), r.clock_rate());
    assert!(!r.as_ptr().is_null());
    assert!(!m.as_mut_ptr().is_null());
}

#[test]
fn buffer_data_mut_round_trip() {
    // append_data で用意した内容を data_mut 経由で書き換え、data で読み戻せることを確認する。
    let mut buffer = Buffer::new();
    buffer.append_data(&[1, 2, 3, 4]);
    {
        let mut r = buffer.as_mut();
        assert_eq!(r.data(), &[1, 2, 3, 4]);
        let data = r.data_mut();
        data[0] = 9;
        data[3] = 8;
        assert_eq!(r.data(), &[9, 2, 3, 8]);
    }
    assert_eq!(buffer.data(), &[9, 2, 3, 8]);

    // 空のバッファでは空スライスを返す。
    let mut empty = Buffer::new();
    assert!(empty.as_mut().data_mut().is_empty());
    assert!(empty.data().is_empty());
}

#[test]
fn cxx_string_round_trip() {
    let mut s = CxxString::from_str("hello");
    assert_eq!(s.len(), 5);
    assert_eq!(
        s.to_string().expect("CxxString の変換に失敗しました"),
        "hello"
    );

    s.append(" world");
    assert_eq!(
        s.to_string().expect("CxxString の変換に失敗しました"),
        "hello world"
    );

    let r = CxxStringRef::from_ptr(
        ConstNonNull::new(s.as_ptr()).expect("ConstNonNull の生成に失敗しました"),
    );
    assert_eq!(r.len(), 11);
    assert_eq!(
        r.to_string().expect("CxxStringRef の変換に失敗しました"),
        "hello world"
    );
}

#[test]
fn time_millis_moves_forward() {
    let start = time_millis();
    std::thread::sleep(Duration::from_millis(10));
    let end = time_millis();
    assert!(
        end >= start,
        "time_millis が単調増加していません: start={start}, end={end}"
    );
}

#[test]
fn random_string_has_requested_length() {
    let s = random_string(8);
    assert_eq!(s.len(), 8);
}

#[test]
fn random_bytes_length_matches() {
    let b = random_bytes(16);
    assert_eq!(b.len(), 16);
}

#[test]
fn random_string_zero_length() {
    let s = random_string(0);
    assert_eq!(s.len(), 0, "長さ 0 を指定したら空文字列が返ること");
}

#[test]
fn random_bytes_zero_length() {
    let b = random_bytes(0);
    assert_eq!(b.len(), 0, "長さ 0 を指定したら空 Vec が返ること");
}

#[test]
fn random_string_usize_values() {
    let s = random_string(65536);
    assert_eq!(s.len(), 65536, "65536 バイトの文字列が返ること");
}

#[test]
fn timestamp_aligner_translates() {
    let mut aligner = TimestampAligner::new();
    let base = aligner.translate(1_000_000, 2_000_000);
    let later = aligner.translate(2_000_000, 3_000_000);
    assert!(
        later >= base,
        "TimestampAligner の結果が期待と異なります: base={base}, later={later}"
    );
}

#[test]
fn string_vector_push_and_get() {
    let mut vec = StringVector::new(0);
    let hello = CxxString::from_str("hello");
    let world = CxxString::from_str("world");
    vec.push(&hello);
    vec.push(&world);

    assert_eq!(vec.len(), 2);
    assert_eq!(vec.get(0).expect("0 番目の取得に失敗しました"), "hello");
    assert_eq!(vec.get(1).expect("1 番目の取得に失敗しました"), "world");
}

#[test]
fn string_vector_get_mut() {
    let mut vec = StringVector::new(0);
    vec.push(&CxxString::from_str("hello"));

    // 所有型の get_mut で取得したハンドル越しに要素を書き換えられることを確認する。
    {
        let mut element = vec.get_mut(0).expect("要素が存在する想定");
        element.append("-world");
        assert_eq!(
            element.to_string().expect("文字列の取得に失敗しました"),
            "hello-world"
        );
    }
    // 書き換えがベクタ本体に反映されていることを確認する。
    assert_eq!(
        vec.get(0).expect("0 番目の取得に失敗しました"),
        "hello-world"
    );

    // StringVectorRefMut 経由でも同じ要素を書き換えられることを確認する。
    {
        let mut borrowed = vec.as_mut();
        let mut element = borrowed.get_mut(0).expect("要素が存在する想定");
        element.append("!");
    }
    assert_eq!(
        vec.get(0).expect("0 番目の取得に失敗しました"),
        "hello-world!"
    );

    // 範囲外の index では Error::OutOfIndex を返すことを確認する。
    assert!(matches!(vec.get_mut(1), Err(Error::OutOfIndex(1))));
    assert!(matches!(vec.as_mut().get_mut(1), Err(Error::OutOfIndex(1))));
}

#[test]
fn sdp_type_round_trip() {
    let offer = SdpType::Offer;
    let val = offer.to_raw();
    let back = SdpType::from_raw(val);
    assert_eq!(back, SdpType::Offer);

    // 未知の値は Unknown として保持され、同じ値へ戻ることを確認する。
    assert_eq!(SdpType::from_raw(999), SdpType::Unknown(999));
    assert_eq!(SdpType::Unknown(999).to_raw(), 999);
}

#[test]
fn media_type_constants() {
    // C 側の定数と Rust 側の値が双方向に対応していることを確認する。
    let cases = [
        (unsafe { ffi::webrtc_MediaType_AUDIO }, MediaType::Audio),
        (unsafe { ffi::webrtc_MediaType_VIDEO }, MediaType::Video),
        (unsafe { ffi::webrtc_MediaType_DATA }, MediaType::Data),
        (
            unsafe { ffi::webrtc_MediaType_UNSUPPORTED },
            MediaType::Unsupported,
        ),
        (unsafe { ffi::webrtc_MediaType_ANY }, MediaType::Any),
    ];
    for (value, expected) in cases {
        assert_eq!(
            expected.to_raw(),
            value,
            "MediaType の to_raw が定数に対応していません"
        );
        assert_eq!(
            MediaType::from_raw(value),
            expected,
            "MediaType の from_raw が定数に対応していません"
        );
    }

    // 未知の値は Unknown として保持され、同じ値へ戻ることを確認する。
    assert_eq!(MediaType::from_raw(999), MediaType::Unknown(999));
    assert_eq!(MediaType::Unknown(999).to_raw(), 999);
}

#[test]
fn common_constants_values() {
    assert_eq!(constants::no_picture_id(), -1);
    assert_eq!(constants::no_tl0_pic_idx(), -1);
    assert_eq!(constants::no_temporal_idx(), 0xFF);
    assert_eq!(constants::no_key_idx(), -1);
}

#[test]
fn session_description_to_string() {
    // datachannel 用の最小構成 SDP を使う。
    let sdp = "v=0\r\n\
                   o=- 0 0 IN IP4 127.0.0.1\r\n\
                   s=-\r\n\
                   t=0 0\r\n\
                   a=group:BUNDLE 0\r\n\
                   m=application 9 UDP/DTLS/SCTP webrtc-datachannel\r\n\
                   c=IN IP4 0.0.0.0\r\n\
                   a=mid:0\r\n\
                   a=sctp-port:5000\r\n\
                   a=max-message-size:262144\r\n";
    let desc = SessionDescription::new(SdpType::Offer, sdp)
        .expect("SessionDescription の生成に失敗しました");
    assert_eq!(desc.sdp_type(), SdpType::Offer);
    let out = desc.to_string().expect("SDP の文字列化に失敗しました");
    assert!(
        out.contains("m=application"),
        "SDP に datachannel 用 m=application が含まれていません: {out}"
    );
}

#[test]
fn sdp_video_format_with_parameters() {
    let fmt = SdpVideoFormat::new_with_parameters(
        "VP8",
        &std::collections::HashMap::from([
            (String::from("profile-id"), String::from("0")),
            (String::from("level"), String::from("3.1")),
        ]),
        &[ScalabilityMode::L1T1, ScalabilityMode::L1T2],
    );
    let params = fmt.as_ref().parameters();
    assert_eq!(params.len(), 2);

    let mut found = std::collections::HashMap::new();
    for (k, v) in params.iter() {
        found.insert(k, v);
    }
    assert_eq!(found.get("profile-id").map(String::as_str), Some("0"));
    assert_eq!(found.get("level").map(String::as_str), Some("3.1"));
    assert_eq!(
        fmt.scalability_modes(),
        vec![ScalabilityMode::L1T1, ScalabilityMode::L1T2]
    );

    let other = SdpVideoFormat::new_with_parameters(
        "VP8",
        &std::collections::HashMap::from([
            (String::from("profile-id"), String::from("0")),
            (String::from("level"), String::from("3.1")),
        ]),
        &[ScalabilityMode::L1T1, ScalabilityMode::L1T2],
    );

    assert!(fmt.is_equal(other.as_ref()));

    let mut cloned = fmt.clone();
    assert!(fmt.is_equal(cloned.as_ref()));
    {
        let mut params = cloned.parameters_mut();
        params.set("packetization-mode", "1");
    }
    let mut has_packetization_mode = false;
    for (k, _) in fmt.as_ref().parameters().iter() {
        if k == "packetization-mode" {
            has_packetization_mode = true;
            break;
        }
    }
    assert!(
        !has_packetization_mode,
        "clone への変更が元の SdpVideoFormat に影響しています"
    );
}

#[test]
fn sdp_video_format_new_has_empty_scalability_modes() {
    let fmt = SdpVideoFormat::new("VP8");
    assert!(fmt.scalability_modes().is_empty());
}

#[test]
fn sdp_audio_format_copies_codec_parameters() {
    let mut source = SdpAudioFormat::new("opus", 48_000, 2);
    source.parameters_mut().set("stereo", "1");

    // パラメータ付きの生成でマップがコピーされ、コピー元の書き換えが伝わらないことを確認する。
    let created =
        SdpAudioFormat::new_with_parameters("opus", 48_000, 2, &source.as_ref().parameters());
    source.parameters_mut().set("stereo", "0");
    assert_eq!(
        created.as_ref().parameters().iter().collect::<Vec<_>>(),
        vec![(String::from("stereo"), String::from("1"))]
    );

    // 既存のフォーマットへの設定では、元のマップをコピー元で置き換える。
    let mut updated = SdpAudioFormat::new("opus", 48_000, 2);
    updated.parameters_mut().set("useinbandfec", "1");
    updated.set_parameters(&source.as_ref().parameters());
    assert_eq!(
        updated.as_ref().parameters().iter().collect::<Vec<_>>(),
        vec![(String::from("stereo"), String::from("0"))]
    );
}

#[test]
fn fuzzy_match_sdp_video_format_prefers_more_parameter_matches() {
    let supported_formats = vec![
        SdpVideoFormat::new_with_parameters(
            "H264",
            &std::collections::HashMap::from([
                (String::from("profile-level-id"), String::from("42e01f")),
                (String::from("packetization-mode"), String::from("1")),
            ]),
            &[],
        ),
        SdpVideoFormat::new_with_parameters(
            "H264",
            &std::collections::HashMap::from([
                (String::from("profile-level-id"), String::from("42e01f")),
                (String::from("packetization-mode"), String::from("0")),
            ]),
            &[],
        ),
    ];
    let requested = SdpVideoFormat::new_with_parameters(
        "H264",
        &std::collections::HashMap::from([
            (String::from("profile-level-id"), String::from("42e01f")),
            (String::from("packetization-mode"), String::from("1")),
            (String::from("x-google-start-bitrate"), String::from("500")),
        ]),
        &[],
    );

    let matched = fuzzy_match_sdp_video_format(&supported_formats, requested.as_ref())
        .expect("fuzzy_match_sdp_video_format が一致するフォーマットを見つけられませんでした");
    let params = matched
        .as_ref()
        .parameters()
        .iter()
        .collect::<std::collections::HashMap<String, String>>();

    assert_eq!(
        params.get("packetization-mode").map(String::as_str),
        Some("1")
    );
}

#[test]
fn fuzzy_match_sdp_video_format_keeps_first_candidate_on_tie() {
    let supported_formats = vec![
        SdpVideoFormat::new_with_parameters(
            "H264",
            &std::collections::HashMap::from([(
                String::from("x-google-start-bitrate"),
                String::from("300"),
            )]),
            &[],
        ),
        SdpVideoFormat::new_with_parameters(
            "H264",
            &std::collections::HashMap::from([(
                String::from("x-google-start-bitrate"),
                String::from("500"),
            )]),
            &[],
        ),
    ];
    let requested = SdpVideoFormat::new("H264");

    let matched = fuzzy_match_sdp_video_format(&supported_formats, requested.as_ref())
        .expect("fuzzy_match_sdp_video_format が一致するフォーマットを見つけられませんでした");
    let params = matched
        .as_ref()
        .parameters()
        .iter()
        .collect::<std::collections::HashMap<String, String>>();

    assert_eq!(
        params.get("x-google-start-bitrate").map(String::as_str),
        Some("300")
    );
}

#[test]
fn fuzzy_match_sdp_video_format_returns_none_for_different_codec_name() {
    let supported_formats = vec![SdpVideoFormat::new("VP8")];
    let requested = SdpVideoFormat::new("H264");

    assert!(fuzzy_match_sdp_video_format(&supported_formats, requested.as_ref()).is_none());
}

#[test]
fn sdp_video_format_is_same_codec_follows_codec_specific_rules() {
    let h264_upper = SdpVideoFormat::new("H264");
    let h264_lower = SdpVideoFormat::new("h264");
    assert!(h264_upper.is_same_codec(h264_lower.as_ref()));

    let h264_packetization_mode_1 = SdpVideoFormat::new_with_parameters(
        "H264",
        &std::collections::HashMap::from([(String::from("packetization-mode"), String::from("1"))]),
        &[],
    );
    assert!(!h264_upper.is_same_codec(h264_packetization_mode_1.as_ref()));

    let h264_profile_a = SdpVideoFormat::new_with_parameters(
        "H264",
        &std::collections::HashMap::from([(
            String::from("profile-level-id"),
            String::from("42e01f"),
        )]),
        &[],
    );
    let h264_profile_b = SdpVideoFormat::new_with_parameters(
        "H264",
        &std::collections::HashMap::from([(
            String::from("profile-level-id"),
            String::from("640c34"),
        )]),
        &[],
    );
    assert!(!h264_profile_a.is_same_codec(h264_profile_b.as_ref()));

    let vp9_profile_0 = SdpVideoFormat::new_with_parameters(
        "VP9",
        &std::collections::HashMap::from([(String::from("profile-id"), String::from("0"))]),
        &[],
    );
    let vp9_profile_2 = SdpVideoFormat::new_with_parameters(
        "VP9",
        &std::collections::HashMap::from([(String::from("profile-id"), String::from("2"))]),
        &[],
    );
    assert!(!vp9_profile_0.is_same_codec(vp9_profile_2.as_ref()));
    assert!(vp9_profile_0.is_same_codec(vp9_profile_0.clone().as_ref()));
}

#[test]
fn scalability_mode_round_trip() {
    let mode = ScalabilityMode::L2T2;
    assert_eq!(
        mode.as_str()
            .expect("ScalabilityMode の文字列化に失敗しました"),
        "L2T2"
    );

    // 既知の値が from_raw と to_raw で往復することを確認する。
    for mode in [
        ScalabilityMode::L1T1,
        ScalabilityMode::L2T2,
        ScalabilityMode::S3T3h,
    ] {
        assert_eq!(ScalabilityMode::from_raw(mode.to_raw()), Some(mode));
    }

    // 未知の値は None を返すことを確認する。
    assert_eq!(ScalabilityMode::from_raw(999), None);
}

#[test]
fn i420_buffer_and_video_frame() {
    let mut buf = I420Buffer::new(4, 4);
    buf.y_data_mut().fill(0x10);
    buf.u_data_mut().fill(0x80);
    buf.v_data_mut().fill(0x90);

    let frame_buffer = buf.cast_to_video_frame_buffer();
    let frame = VideoFrame::builder(&frame_buffer)
        .set_timestamp_us(12345)
        .set_timestamp_rtp(0)
        .build();
    assert_eq!(frame.width(), 4);
    assert_eq!(frame.height(), 4);
    assert_eq!(frame.timestamp_us(), 12345);

    let mut copied = frame.buffer();
    let copied = copied
        .to_i420()
        .expect("VideoFrameBuffer から I420Buffer への変換に失敗しました");
    assert_eq!(copied.y_data()[0], 0x10);
}

#[test]
fn video_frame_set_video_frame_buffer_replaces_buffer() {
    let src = I420Buffer::new(2, 2);
    let src_buffer = src.cast_to_video_frame_buffer();
    let dst = I420Buffer::new(4, 2);
    let dst_buffer = dst.cast_to_video_frame_buffer();

    let mut frame = VideoFrame::builder(&src_buffer)
        .set_timestamp_us(123)
        .build();
    frame.set_video_frame_buffer(&dst_buffer);

    assert_eq!(frame.width(), 4);
    assert_eq!(frame.height(), 2);
    assert_eq!(frame.timestamp_us(), 123);
}

#[test]
fn video_codec_ref_getter_setter_and_simulcast_stream_ref_roundtrip() {
    let mut codec = VideoCodec::new();
    codec.set_codec_type(VideoCodecType::Av1);
    codec.set_width(1280);
    codec.set_height(720);
    codec.set_start_bitrate_kbps(1200);
    codec.set_min_bitrate_kbps(300);
    codec.set_max_bitrate_kbps(2500);
    codec.set_max_framerate(60);
    codec.set_number_of_simulcast_streams(2);

    assert_eq!(codec.codec_type(), VideoCodecType::Av1);
    assert_eq!(codec.width(), 1280);
    assert_eq!(codec.height(), 720);
    assert_eq!(codec.start_bitrate_kbps(), 1200);
    assert_eq!(codec.min_bitrate_kbps(), 300);
    assert_eq!(codec.max_bitrate_kbps(), 2500);
    assert_eq!(codec.max_framerate(), 60);
    assert_eq!(codec.number_of_simulcast_streams(), 2);

    // 配列サイズの公開メソッドが libwebrtc の定数と一致することを確認する。
    assert_eq!(constants::max_simulcast_streams(), 3);
    assert_eq!(constants::max_spatial_layers(), 5);

    {
        let mut stream0 = codec
            .simulcast_stream_mut(0)
            .expect("simulcast stream 0 の取得に失敗");
        stream0.set_width(640);
        stream0.set_height(360);
        stream0.set_min_bitrate_kbps(150);
        stream0.set_target_bitrate_kbps(500);
        stream0.set_max_bitrate_kbps(900);
        assert_eq!(stream0.width(), 640);
        assert_eq!(stream0.height(), 360);
        assert_eq!(stream0.min_bitrate_kbps(), 150);
        assert_eq!(stream0.target_bitrate_kbps(), 500);
        assert_eq!(stream0.max_bitrate_kbps(), 900);
    }
    {
        let mut stream1 = codec
            .simulcast_stream_mut(1)
            .expect("simulcast stream 1 の取得に失敗");
        stream1.set_width(320);
        stream1.set_height(180);
        stream1.set_min_bitrate_kbps(80);
        stream1.set_target_bitrate_kbps(240);
        stream1.set_max_bitrate_kbps(400);
        assert_eq!(stream1.width(), 320);
        assert_eq!(stream1.height(), 180);
        assert_eq!(stream1.min_bitrate_kbps(), 80);
        assert_eq!(stream1.target_bitrate_kbps(), 240);
        assert_eq!(stream1.max_bitrate_kbps(), 400);
    }

    assert!(codec.simulcast_stream(2).is_none());
    let cloned = codec.as_ref().to_owned();
    assert_eq!(cloned.codec_type(), VideoCodecType::Av1);
    assert_eq!(cloned.width(), 1280);
    assert_eq!(cloned.height(), 720);
    assert_eq!(cloned.number_of_simulcast_streams(), 2);
}

#[test]
fn i420_buffer_mutable_planes_and_video_frame_rtp_timestamp() {
    let mut buf = I420Buffer::new(4, 4);
    buf.y_data_mut().fill(0x11);
    buf.u_data_mut().fill(0x22);
    buf.v_data_mut().fill(0x33);
    assert!(buf.y_data().iter().all(|&v| v == 0x11));
    assert!(buf.u_data().iter().all(|&v| v == 0x22));
    assert!(buf.v_data().iter().all(|&v| v == 0x33));

    let frame_buffer = buf.cast_to_video_frame_buffer();
    let frame = VideoFrame::builder(&frame_buffer)
        .set_timestamp_us(12345)
        .set_timestamp_rtp(67890)
        .build();
    assert_eq!(frame.timestamp_us(), 12345);
    assert_eq!(frame.rtp_timestamp(), 67890);
    assert_eq!(frame.as_ref().rtp_timestamp(), 67890);
}

#[test]
fn video_frame_clone() {
    let mut buf = I420Buffer::new(4, 4);
    buf.y_data_mut().fill(0x44);
    buf.u_data_mut().fill(0x55);
    buf.v_data_mut().fill(0x66);

    let frame_buffer = buf.cast_to_video_frame_buffer();
    let frame = VideoFrame::builder(&frame_buffer)
        .set_timestamp_us(11111)
        .set_timestamp_rtp(22222)
        .build();
    let cloned = frame.clone();

    assert_eq!(cloned.width(), frame.width());
    assert_eq!(cloned.height(), frame.height());
    assert_eq!(cloned.timestamp_us(), frame.timestamp_us());
    assert_eq!(cloned.rtp_timestamp(), frame.rtp_timestamp());
    assert_ne!(cloned.as_ref().as_ptr(), frame.as_ref().as_ptr());

    let mut copied = cloned.buffer();
    let copied = copied
        .to_i420()
        .expect("clone した VideoFrame の buffer 変換に失敗しました");
    assert_eq!(copied.y_data()[0], 0x44);
}

#[test]
fn video_frame_ref_to_owned() {
    let mut buf = I420Buffer::new(4, 4);
    buf.y_data_mut().fill(0x77);
    buf.u_data_mut().fill(0x88);
    buf.v_data_mut().fill(0x99);

    let frame_buffer = buf.cast_to_video_frame_buffer();
    let frame = VideoFrame::builder(&frame_buffer)
        .set_timestamp_us(33333)
        .set_timestamp_rtp(44444)
        .build();
    let copied = frame.as_ref().to_owned();

    assert_eq!(copied.width(), frame.width());
    assert_eq!(copied.height(), frame.height());
    assert_eq!(copied.timestamp_us(), frame.timestamp_us());
    assert_eq!(copied.rtp_timestamp(), frame.rtp_timestamp());
    assert_ne!(copied.as_ref().as_ptr(), frame.as_ref().as_ptr());

    let mut copied_buffer = copied.buffer();
    let copied_i420 = copied_buffer
        .to_i420()
        .expect("to_owned した VideoFrame の buffer 変換に失敗しました");
    assert_eq!(copied_i420.y_data()[0], 0x77);
}

#[test]
fn video_frame_update_rect_roundtrip() {
    let mut rect = VideoFrameUpdateRect::new();
    rect.set_offset_x(11);
    rect.set_offset_y(22);
    rect.set_width(33);
    rect.set_height(44);

    assert_eq!(rect.offset_x(), 11);
    assert_eq!(rect.offset_y(), 22);
    assert_eq!(rect.width(), 33);
    assert_eq!(rect.height(), 44);
}

#[test]
fn video_frame_builder_roundtrip_all_fields() {
    let i420 = I420Buffer::new(4, 4);
    let frame_buffer = i420.cast_to_video_frame_buffer();
    let mut update_rect = VideoFrameUpdateRect::new();
    update_rect.set_offset_x(1);
    update_rect.set_offset_y(2);
    update_rect.set_width(3);
    update_rect.set_height(4);
    let color_space = ColorSpace::new();
    let color_space_string = color_space
        .as_string()
        .expect("ColorSpace::as_string に失敗しました");

    let presentation_timestamp = Duration::from_micros(1_234_567);
    let reference_time = Duration::from_micros(2_345_678);
    let frame = VideoFrame::builder(&frame_buffer)
        .set_timestamp_us(765_432)
        .set_timestamp_rtp(1122)
        .set_id(5566)
        .set_ntp_time_ms(7788)
        .set_rotation(VideoRotation::R270)
        .set_presentation_timestamp(Some(presentation_timestamp))
        .set_reference_time(Some(reference_time))
        .set_color_space(Some(&color_space))
        .set_update_rect(Some(&update_rect))
        .set_is_repeat_frame(true)
        .build();

    assert_eq!(frame.timestamp_us(), 765_432);
    assert_eq!(frame.rtp_timestamp(), 1122);
    assert_eq!(frame.id(), 5566);
    assert_eq!(frame.ntp_time_ms(), 7788);
    assert_eq!(frame.rotation(), VideoRotation::R270);
    assert_eq!(frame.presentation_timestamp(), Some(presentation_timestamp));
    assert_eq!(frame.reference_time(), Some(reference_time));
    assert!(frame.has_update_rect());
    assert!(frame.is_repeat_frame());
    let frame_update_rect = frame.update_rect();
    assert_eq!(frame_update_rect.offset_x(), 1);
    assert_eq!(frame_update_rect.offset_y(), 2);
    assert_eq!(frame_update_rect.width(), 3);
    assert_eq!(frame_update_rect.height(), 4);
    let frame_color_space = frame
        .color_space()
        .expect("ColorSpace が設定されていません");
    assert_eq!(
        frame_color_space
            .as_string()
            .expect("VideoFrame::color_space の as_string に失敗しました"),
        color_space_string
    );

    let frame_ref = frame.as_ref();
    assert_eq!(frame_ref.id(), 5566);
    assert_eq!(frame_ref.ntp_time_ms(), 7788);
    assert_eq!(frame_ref.rotation(), VideoRotation::R270);
    assert_eq!(
        frame_ref.presentation_timestamp(),
        Some(presentation_timestamp)
    );
    assert_eq!(frame_ref.reference_time(), Some(reference_time));
    assert!(frame_ref.has_update_rect());
    assert!(frame_ref.is_repeat_frame());
}

#[test]
fn video_frame_builder_none_update_rect() {
    let i420 = I420Buffer::new(2, 2);
    let frame_buffer = i420.cast_to_video_frame_buffer();
    let frame = VideoFrame::builder(&frame_buffer)
        .set_timestamp_us(10)
        .set_update_rect(None)
        .build();

    assert!(!frame.has_update_rect());
    let update_rect = frame.update_rect();
    assert_eq!(update_rect.offset_x(), 0);
    assert_eq!(update_rect.offset_y(), 0);
    assert_eq!(update_rect.width(), frame.width());
    assert_eq!(update_rect.height(), frame.height());
}

#[test]
#[should_panic(expected = "Duration microseconds overflowed i64")]
fn video_frame_builder_overflow_duration_panics() {
    let i420 = I420Buffer::new(2, 2);
    let frame_buffer = i420.cast_to_video_frame_buffer();
    let overflow = Duration::from_micros(i64::MAX as u64 + 1);
    let _ = VideoFrame::builder(&frame_buffer).set_presentation_timestamp(Some(overflow));
}

#[test]
fn i420_buffer_chroma_dimensions_for_odd_size() {
    let width = 5;
    let height = 3;
    let buf = I420Buffer::new(width, height);

    assert_eq!(buf.chroma_width(), 3);
    assert_eq!(buf.chroma_height(), 2);
    assert_eq!(
        buf.u_data().len(),
        (buf.stride_u() as usize) * (buf.chroma_height() as usize)
    );
    assert_eq!(
        buf.v_data().len(),
        (buf.stride_v() as usize) * (buf.chroma_height() as usize)
    );
}

#[test]
fn i420_buffer_new_with_strides_preserves_stride_and_plane_lengths() {
    let width = 5;
    let height = 3;
    let stride_y = 8;
    let stride_u = 4;
    let stride_v = 6;
    let buf = I420Buffer::new_with_strides(width, height, stride_y, stride_u, stride_v);

    assert_eq!(buf.width(), width);
    assert_eq!(buf.height(), height);
    assert_eq!(buf.stride_y(), stride_y);
    assert_eq!(buf.stride_u(), stride_u);
    assert_eq!(buf.stride_v(), stride_v);
    assert_eq!(buf.y_data().len(), (stride_y * height) as usize);
    assert_eq!(
        buf.u_data().len(),
        (stride_u * buf.chroma_height()) as usize
    );
    assert_eq!(
        buf.v_data().len(),
        (stride_v * buf.chroma_height()) as usize
    );
}

#[test]
fn i420_buffer_data_and_data_mut_use_contiguous_memory_with_padding() {
    let width = 5;
    let height = 3;
    let stride_y = 8;
    let stride_u = 4;
    let stride_v = 6;
    let chroma_height = (height as usize).div_ceil(2);
    let len_y = (stride_y as usize) * (height as usize);
    let len_u = (stride_u as usize) * chroma_height;
    let len_v = (stride_v as usize) * chroma_height;
    let total_len = len_y + len_u + len_v;
    let mut buf = I420Buffer::new_with_strides(width, height, stride_y, stride_u, stride_v);

    let base = buf.data().as_ptr() as usize;
    assert_eq!(buf.data().len(), total_len);
    assert_eq!(buf.y_data().as_ptr() as usize, base);
    assert_eq!(buf.u_data().as_ptr() as usize - base, len_y);
    assert_eq!(buf.v_data().as_ptr() as usize - base, len_y + len_u);

    {
        let data = buf.data_mut();
        data[0] = 0x11;
        data[len_y] = 0x22;
        data[len_y + len_u] = 0x33;
        data[total_len - 1] = 0x44;
    }

    assert_eq!(buf.y_data()[0], 0x11);
    assert_eq!(buf.u_data()[0], 0x22);
    assert_eq!(buf.v_data()[0], 0x33);
    assert_eq!(buf.v_data()[len_v - 1], 0x44);
}

#[test]
fn nv12_buffer_planes_kind_and_to_i420() {
    let width = 4;
    let height = 3;
    let mut buf = NV12Buffer::new(width, height);

    assert_eq!(buf.width(), width);
    assert_eq!(buf.height(), height);
    assert_eq!(buf.y_data().len(), (buf.stride_y() * height) as usize);
    assert_eq!(
        buf.uv_data().len(),
        (buf.stride_uv() as usize) * (height as usize).div_ceil(2)
    );

    for (i, v) in buf.y_data_mut().iter_mut().enumerate() {
        *v = (i as u8).wrapping_add(0x10);
    }
    for uv in buf.uv_data_mut().as_chunks_mut::<2>().0 {
        uv[0] = 0x44;
        uv[1] = 0x88;
    }

    let mut frame_buffer = buf.cast_to_video_frame_buffer();
    assert_eq!(frame_buffer.kind(), VideoFrameBufferKind::Nv12);

    let i420 = frame_buffer
        .to_i420()
        .expect("VideoFrameBuffer から I420Buffer への変換に失敗しました");
    assert_eq!(i420.y_data(), buf.y_data());
    assert!(i420.u_data().iter().all(|&v| v == 0x44));
    assert!(i420.v_data().iter().all(|&v| v == 0x88));
}

#[test]
fn nv12_buffer_chroma_dimensions_for_odd_size() {
    let width = 5;
    let height = 3;
    let buf = NV12Buffer::new(width, height);

    assert_eq!(buf.chroma_width(), 3);
    assert_eq!(buf.chroma_height(), 2);
    assert_eq!(
        buf.uv_data().len(),
        (buf.stride_uv() as usize) * (buf.chroma_height() as usize)
    );
}

#[test]
fn nv12_buffer_new_with_strides_preserves_stride_and_plane_lengths() {
    let width = 5;
    let height = 3;
    let stride_y = 8;
    let stride_uv = 8;
    let buf = NV12Buffer::new_with_strides(width, height, stride_y, stride_uv);

    assert_eq!(buf.width(), width);
    assert_eq!(buf.height(), height);
    assert_eq!(buf.stride_y(), stride_y);
    assert_eq!(buf.stride_uv(), stride_uv);
    assert_eq!(buf.y_data().len(), (stride_y * height) as usize);
    assert_eq!(
        buf.uv_data().len(),
        (stride_uv * buf.chroma_height()) as usize
    );
}

#[test]
fn nv12_buffer_data_and_data_mut_use_contiguous_memory_with_padding() {
    let width = 5;
    let height = 3;
    let stride_y = 8;
    let stride_uv = 8;
    let chroma_height = (height as usize).div_ceil(2);
    let len_y = (stride_y as usize) * (height as usize);
    let len_uv = (stride_uv as usize) * chroma_height;
    let total_len = len_y + len_uv;
    let mut buf = NV12Buffer::new_with_strides(width, height, stride_y, stride_uv);

    let base = buf.data().as_ptr() as usize;
    assert_eq!(buf.data().len(), total_len);
    assert_eq!(buf.y_data().as_ptr() as usize, base);
    assert_eq!(buf.uv_data().as_ptr() as usize - base, len_y);

    {
        let data = buf.data_mut();
        data[0] = 0x11;
        data[len_y] = 0x22;
        data[total_len - 1] = 0x33;
    }

    assert_eq!(buf.y_data()[0], 0x11);
    assert_eq!(buf.uv_data()[0], 0x22);
    assert_eq!(buf.uv_data()[len_uv - 1], 0x33);
}

#[test]
fn nv12_buffer_crop_and_scale_from() {
    let mut src = NV12Buffer::new(4, 4);
    src.y_data_mut().fill(0x11);
    for uv in src.uv_data_mut().as_chunks_mut::<2>().0 {
        uv[0] = 0x22;
        uv[1] = 0x66;
    }

    let mut dst = NV12Buffer::new(2, 2);
    dst.crop_and_scale_from(&src, 0, 0, 4, 4);

    assert!(dst.y_data().iter().all(|&v| v == 0x11));
    for uv in dst.uv_data().as_chunks::<2>().0 {
        assert_eq!(uv[0], 0x22);
        assert_eq!(uv[1], 0x66);
    }

    let mut frame_buffer = dst.cast_to_video_frame_buffer();
    assert_eq!(frame_buffer.kind(), VideoFrameBufferKind::Nv12);
    let i420 = frame_buffer
        .to_i420()
        .expect("VideoFrameBuffer から I420Buffer への変換に失敗しました");
    assert!(i420.y_data().iter().all(|&v| v == 0x11));
    assert!(i420.u_data().iter().all(|&v| v == 0x22));
    assert!(i420.v_data().iter().all(|&v| v == 0x66));
}

#[test]
fn video_frame_buffer_handler_native_roundtrip() {
    struct NativeBufferHandler;

    impl VideoFrameBufferHandler for NativeBufferHandler {
        fn width(&self) -> i32 {
            2
        }

        fn height(&self) -> i32 {
            2
        }

        fn to_i420(&mut self) -> Option<I420Buffer> {
            let mut buffer = I420Buffer::new(2, 2);
            buffer.y_data_mut().fill(0x12);
            buffer.u_data_mut().fill(0x34);
            buffer.v_data_mut().fill(0x56);
            Some(buffer)
        }
    }

    let mut buffer = VideoFrameBuffer::new_with_handler(Box::new(NativeBufferHandler));
    assert_eq!(buffer.kind(), VideoFrameBufferKind::Native);
    assert_eq!(buffer.width(), 2);
    assert_eq!(buffer.height(), 2);

    let converted = buffer
        .to_i420()
        .expect("VideoFrameBufferHandler の ToI420 が None になりました");
    assert_eq!(converted.y_data()[0], 0x12);

    let frame = VideoFrame::builder(&buffer)
        .set_timestamp_us(12345)
        .set_timestamp_rtp(67890)
        .build();
    assert_eq!(frame.width(), 2);
    assert_eq!(frame.height(), 2);
    assert_eq!(frame.timestamp_us(), 12345);
    assert_eq!(frame.rtp_timestamp(), 67890);

    let mut frame_buffer = frame.buffer();
    assert_eq!(frame_buffer.kind(), VideoFrameBufferKind::Native);
    let frame_i420 = frame_buffer
        .to_i420()
        .expect("VideoFrame の VideoFrameBuffer から I420 変換に失敗しました");
    assert_eq!(frame_i420.y_data()[0], 0x12);
}

#[test]
fn video_frame_buffer_handler_custom_type_roundtrip() {
    struct I420TypeBufferHandler;

    impl VideoFrameBufferHandler for I420TypeBufferHandler {
        fn kind(&self) -> VideoFrameBufferKind {
            VideoFrameBufferKind::I420
        }

        fn width(&self) -> i32 {
            2
        }

        fn height(&self) -> i32 {
            2
        }

        fn to_i420(&mut self) -> Option<I420Buffer> {
            let mut buffer = I420Buffer::new(2, 2);
            buffer.y_data_mut().fill(0x77);
            buffer.u_data_mut().fill(0x88);
            buffer.v_data_mut().fill(0x99);
            Some(buffer)
        }
    }

    let buffer = VideoFrameBuffer::new_with_handler(Box::new(I420TypeBufferHandler));
    assert_eq!(buffer.kind(), VideoFrameBufferKind::I420);

    let frame = VideoFrame::builder(&buffer)
        .set_timestamp_us(222)
        .set_timestamp_rtp(333)
        .build();
    let mut frame_buffer = frame.buffer();
    assert_eq!(frame_buffer.kind(), VideoFrameBufferKind::I420);

    let converted = frame_buffer
        .to_i420()
        .expect("VideoFrameBuffer の I420 変換に失敗しました");
    assert_eq!(converted.y_data()[0], 0x77);
}

#[test]
fn video_frame_buffer_handler_to_i420_none() {
    struct NoI420BufferHandler;

    impl VideoFrameBufferHandler for NoI420BufferHandler {
        fn width(&self) -> i32 {
            2
        }

        fn height(&self) -> i32 {
            2
        }

        fn to_i420(&mut self) -> Option<I420Buffer> {
            None
        }
    }

    let mut buffer = VideoFrameBuffer::new_with_handler(Box::new(NoI420BufferHandler));
    assert!(buffer.to_i420().is_none());

    let frame = VideoFrame::builder(&buffer)
        .set_timestamp_us(100)
        .set_timestamp_rtp(0)
        .build();
    let mut frame_buffer = frame.buffer();
    assert!(frame_buffer.to_i420().is_none());
}

#[test]
fn video_frame_buffer_crop_and_scale_from_i420_buffer() {
    let mut src = I420Buffer::new(4, 4);
    src.y_data_mut().fill(0x10);
    src.u_data_mut().fill(0x20);
    src.v_data_mut().fill(0x30);

    let mut frame_buffer = src.cast_to_video_frame_buffer();
    let scaled = frame_buffer
        .scale(2, 2)
        .expect("VideoFrameBuffer::scale の変換に失敗しました");
    assert_eq!(scaled.width(), 2);
    assert_eq!(scaled.height(), 2);

    let mut frame_buffer = src.cast_to_video_frame_buffer();
    let cropped_scaled = frame_buffer
        .crop_and_scale(1, 1, 2, 2, 3, 3)
        .expect("VideoFrameBuffer::crop_and_scale の変換に失敗しました");
    assert_eq!(cropped_scaled.width(), 3);
    assert_eq!(cropped_scaled.height(), 3);
}

#[test]
fn video_frame_buffer_handler_crop_and_scale_callback() {
    // (offset_x, offset_y, crop_width, crop_height, scaled_width, scaled_height)
    type CropAndScaleArgs = (i32, i32, i32, i32, i32, i32);

    struct CropAndScaleBufferHandler {
        called: Arc<AtomicBool>,
        args: Arc<Mutex<Option<CropAndScaleArgs>>>,
    }

    impl VideoFrameBufferHandler for CropAndScaleBufferHandler {
        fn width(&self) -> i32 {
            8
        }

        fn height(&self) -> i32 {
            8
        }

        fn to_i420(&mut self) -> Option<I420Buffer> {
            Some(I420Buffer::new(8, 8))
        }

        fn crop_and_scale(
            &mut self,
            offset_x: i32,
            offset_y: i32,
            crop_width: i32,
            crop_height: i32,
            scaled_width: i32,
            scaled_height: i32,
        ) -> Option<VideoFrameBuffer> {
            self.called.store(true, Ordering::SeqCst);
            *self.args.lock().expect("args のロックに失敗しました") = Some((
                offset_x,
                offset_y,
                crop_width,
                crop_height,
                scaled_width,
                scaled_height,
            ));
            Some(I420Buffer::new(scaled_width, scaled_height).cast_to_video_frame_buffer())
        }
    }

    let called = Arc::new(AtomicBool::new(false));
    let args = Arc::new(Mutex::new(None));
    let handler = CropAndScaleBufferHandler {
        called: Arc::clone(&called),
        args: Arc::clone(&args),
    };
    let mut buffer = VideoFrameBuffer::new_with_handler(Box::new(handler));

    let scaled = buffer
        .crop_and_scale(1, 2, 3, 4, 5, 6)
        .expect("VideoFrameBufferHandler::crop_and_scale の実行に失敗しました");

    assert!(called.load(Ordering::SeqCst));
    assert_eq!(
        *args.lock().expect("args のロックに失敗しました"),
        Some((1, 2, 3, 4, 5, 6))
    );
    assert_eq!(scaled.width(), 5);
    assert_eq!(scaled.height(), 6);
}

#[test]
fn video_frame_buffer_handler_crop_and_scale_fallback() {
    struct NoCropAndScaleBufferHandler;

    impl VideoFrameBufferHandler for NoCropAndScaleBufferHandler {
        fn width(&self) -> i32 {
            4
        }

        fn height(&self) -> i32 {
            4
        }

        fn to_i420(&mut self) -> Option<I420Buffer> {
            let mut buffer = I420Buffer::new(4, 4);
            buffer.y_data_mut().fill(0x55);
            buffer.u_data_mut().fill(0x66);
            buffer.v_data_mut().fill(0x77);
            Some(buffer)
        }
    }

    let mut buffer = VideoFrameBuffer::new_with_handler(Box::new(NoCropAndScaleBufferHandler));
    let scaled = buffer
        .scale(2, 2)
        .expect("VideoFrameBuffer::scale のフォールバックに失敗しました");
    assert_eq!(scaled.width(), 2);
    assert_eq!(scaled.height(), 2);
}

#[test]
fn video_frame_buffer_as_native_roundtrip() {
    struct DowncastBufferHandler {
        value: u8,
    }

    impl VideoFrameBufferHandler for DowncastBufferHandler {
        fn width(&self) -> i32 {
            2
        }

        fn height(&self) -> i32 {
            2
        }

        fn to_i420(&mut self) -> Option<I420Buffer> {
            let mut buffer = I420Buffer::new(2, 2);
            buffer.y_data_mut().fill(self.value);
            buffer.u_data_mut().fill(0x01);
            buffer.v_data_mut().fill(0x02);
            Some(buffer)
        }
    }

    let mut buffer =
        VideoFrameBuffer::new_with_handler(Box::new(DowncastBufferHandler { value: 7 }));
    // Safety: このテストでは同一実体への同時アクセスを行いません。
    let handler = unsafe { buffer.as_native_ref::<DowncastBufferHandler>() }
        .expect("as_native_ref が失敗しました");
    assert_eq!(handler.value, 7);

    // Safety: このテストでは同一実体への同時アクセスを行いません。
    let handler = unsafe { buffer.as_native_mut::<DowncastBufferHandler>() }
        .expect("as_native_mut が失敗しました");
    handler.value = 9;

    // Safety: このテストでは同一実体への同時アクセスを行いません。
    let handler = unsafe { buffer.as_native_ref::<DowncastBufferHandler>() }
        .expect("as_native_ref が失敗しました");
    assert_eq!(handler.value, 9);

    let i420 = buffer
        .to_i420()
        .expect("VideoFrameBuffer の I420 変換に失敗しました");
    assert_eq!(i420.y_data()[0], 9);
}

#[test]
fn video_frame_buffer_as_native_clone_and_frame_buffer() {
    struct DowncastBufferHandler {
        value: u8,
    }

    impl VideoFrameBufferHandler for DowncastBufferHandler {
        fn width(&self) -> i32 {
            2
        }

        fn height(&self) -> i32 {
            2
        }

        fn to_i420(&mut self) -> Option<I420Buffer> {
            let mut buffer = I420Buffer::new(2, 2);
            buffer.y_data_mut().fill(self.value);
            buffer.u_data_mut().fill(0x11);
            buffer.v_data_mut().fill(0x22);
            Some(buffer)
        }
    }

    let mut buffer =
        VideoFrameBuffer::new_with_handler(Box::new(DowncastBufferHandler { value: 3 }));
    // Safety: このテストでは同一実体への同時アクセスを行いません。
    unsafe { buffer.as_native_mut::<DowncastBufferHandler>() }
        .expect("as_native_mut が失敗しました")
        .value = 5;

    let cloned = buffer.clone();
    // Safety: このテストでは同一実体への同時アクセスを行いません。
    let cloned_handler = unsafe { cloned.as_native_ref::<DowncastBufferHandler>() }
        .expect("clone からの as_native_ref が失敗しました");
    assert_eq!(cloned_handler.value, 5);

    let frame = VideoFrame::builder(&buffer)
        .set_timestamp_us(10)
        .set_timestamp_rtp(20)
        .build();
    let frame_buffer = frame.buffer();
    // Safety: このテストでは同一実体への同時アクセスを行いません。
    let frame_handler = unsafe { frame_buffer.as_native_ref::<DowncastBufferHandler>() }
        .expect("VideoFrame::buffer からの as_native_ref が失敗しました");
    assert_eq!(frame_handler.value, 5);
}

#[test]
fn video_frame_buffer_as_native_returns_none_for_builtin_buffers() {
    struct NativeBufferHandler;

    impl VideoFrameBufferHandler for NativeBufferHandler {
        fn width(&self) -> i32 {
            1
        }

        fn height(&self) -> i32 {
            1
        }

        fn to_i420(&mut self) -> Option<I420Buffer> {
            Some(I420Buffer::new(1, 1))
        }
    }

    let i420 = I420Buffer::new(2, 2);
    let mut i420_frame_buffer = i420.cast_to_video_frame_buffer();
    // Safety: 参照を取り出すだけで、同時アクセスは行いません。
    assert!(unsafe {
        i420_frame_buffer
            .as_native_ref::<NativeBufferHandler>()
            .is_none()
    });
    // Safety: 参照を取り出すだけで、同時アクセスは行いません。
    assert!(unsafe {
        i420_frame_buffer
            .as_native_mut::<NativeBufferHandler>()
            .is_none()
    });

    let nv12 = NV12Buffer::new(2, 2);
    let mut nv12_frame_buffer = nv12.cast_to_video_frame_buffer();
    // Safety: 参照を取り出すだけで、同時アクセスは行いません。
    assert!(unsafe {
        nv12_frame_buffer
            .as_native_ref::<NativeBufferHandler>()
            .is_none()
    });
    // Safety: 参照を取り出すだけで、同時アクセスは行いません。
    assert!(unsafe {
        nv12_frame_buffer
            .as_native_mut::<NativeBufferHandler>()
            .is_none()
    });
}

#[test]
fn video_frame_buffer_as_i420_and_as_nv12() {
    let i420 = I420Buffer::new(2, 2);
    let i420_frame_buffer = i420.cast_to_video_frame_buffer();
    let i420_view = i420_frame_buffer
        .as_i420()
        .expect("I420 buffer の as_i420 に失敗しました");
    assert_eq!(i420_view.width(), 2);
    assert_eq!(i420_view.height(), 2);
    assert!(i420_frame_buffer.as_nv12().is_none());

    let nv12 = NV12Buffer::new(2, 2);
    let nv12_frame_buffer = nv12.cast_to_video_frame_buffer();
    let nv12_view = nv12_frame_buffer
        .as_nv12()
        .expect("NV12 buffer の as_nv12 に失敗しました");
    assert_eq!(nv12_view.width(), 2);
    assert_eq!(nv12_view.height(), 2);
    assert!(nv12_frame_buffer.as_i420().is_none());
}

#[test]
fn video_frame_buffer_as_i420_and_as_nv12_return_none_for_native() {
    struct NativeBufferHandler;

    impl VideoFrameBufferHandler for NativeBufferHandler {
        fn width(&self) -> i32 {
            2
        }

        fn height(&self) -> i32 {
            2
        }

        fn to_i420(&mut self) -> Option<I420Buffer> {
            Some(I420Buffer::new(2, 2))
        }
    }

    let frame_buffer = VideoFrameBuffer::new_with_handler(Box::new(NativeBufferHandler));
    assert!(frame_buffer.as_i420().is_none());
    assert!(frame_buffer.as_nv12().is_none());
}

#[test]
fn logging_functions_are_callable() {
    // severity は Info にしておく。実際のログ内容は検証しない。
    // initialize_logging は最初のログ出力前に呼ぶ必要があるが、テストの実行順序は
    // 保証されないため戻り値の検証は行わない。
    let mut config = log::LoggingConfig::new();
    config.set_min_severity(log::Severity::Info);
    config.set_debug_severity(log::Severity::Info);
    config.set_log_timestamp(true);
    config.set_log_thread(true);
    config.set_log_queue_name(true);
    config.set_log_to_stderr(true);
    config.set_log_prefix("prefix");
    assert_eq!(config.min_severity(), log::Severity::Info);
    assert_eq!(config.debug_severity(), log::Severity::Info);
    assert!(config.log_timestamp());
    assert!(config.log_thread());
    assert!(config.log_queue_name());
    assert!(config.log_to_stderr());
    assert_eq!(config.log_prefix().unwrap(), "prefix");
    log::initialize_logging(config);
    log::print(log::Severity::Info, "webrtc-c", 0, "log test");
}

#[test]
fn logging_long_message_is_not_truncated() {
    // webrtc_c のログは C++ 側 (webrtc::LogMessage) が stderr へ直接書き込むため、
    // Rust テストハーネスの標準的な出力キャプチャでは捕捉できない。
    // テストバイナリをサブプロセスとして起動して stderr を捕捉し、
    // 出力内容を照合する方式で検証する。
    let exe = std::env::current_exe().expect("テストバイナリのパスを取得できませんでした");
    for len in [16, 4096, 70000] {
        // 16 は短いメッセージ、4096 は 4 KiB、70000 は 64 KiB を超える
        // 長文メッセージの代表。
        let output = std::process::Command::new(&exe)
            .args(["--exact", "tests::logging_message_helper"])
            .env("WEBRTC_LOG_MESSAGE_LEN", len.to_string())
            .stderr(std::process::Stdio::piped())
            .output()
            .expect("サブプロセスの実行に失敗しました");
        assert!(
            output.status.success(),
            "ログ出力のサブプロセスが失敗しました: {}",
            String::from_utf8_lossy(&output.stdout)
        );
        let stderr = String::from_utf8(output.stderr)
            .expect("サブプロセスの stderr が UTF-8 ではありません");
        // stderr にはヘッダー（時刻・スレッド ID など）が付く可能性があるため、
        // 'A' の総数ではなく「連続する 'A' の最大長」で照合する。
        // 切り詰められていれば連続長は len 未満になり、ヘッダーに 'A' が
        // 含まれていてもメッセージ長の検証に影響しない。
        let max_a_run = stderr
            .chars()
            .fold((0, 0), |(best, current), c| {
                if c == 'A' {
                    (best.max(current + 1), current + 1)
                } else {
                    (best, 0)
                }
            })
            .0;
        assert_eq!(
            max_a_run, len,
            "len={len} のメッセージが切り詰められずに出力されていません\nstderr:\n{stderr}"
        );
    }
}

#[test]
fn logging_message_helper() {
    // 通常のテスト実行では、プロセス全体のログ設定を変更しない。
    let Ok(len) = std::env::var("WEBRTC_LOG_MESSAGE_LEN") else {
        return;
    };
    let len = len
        .parse::<usize>()
        .expect("WEBRTC_LOG_MESSAGE_LEN は数値で指定してください");

    // libwebrtc のリリースビルドではデバッグ出力が既定で無効なので、明示的に有効にする。
    let mut config = log::LoggingConfig::new();
    config.set_debug_severity(log::Severity::Info);
    config.set_log_to_stderr(true);
    assert!(
        log::initialize_logging(config),
        "ログの初期化に失敗しました"
    );
    let message = "A".repeat(len);
    log::print(log::Severity::Info, "webrtc-c", 0, &message);
}

#[test]
fn logging_sink_drop_releases_handler() {
    struct TestSinkHandler {
        destroyed: Arc<AtomicBool>,
    }

    impl log::LogSinkHandler for TestSinkHandler {}

    impl Drop for TestSinkHandler {
        fn drop(&mut self) {
            self.destroyed.store(true, Ordering::SeqCst);
        }
    }

    // LogSink 単体の drop で OnDestroy が呼ばれ、handler が解放されることと、
    // 二重解放でないことを検証する。
    let destroyed = Arc::new(AtomicBool::new(false));
    let sink = log::LogSink::new_with_handler(Box::new(TestSinkHandler {
        destroyed: destroyed.clone(),
    }));
    drop(sink);
    assert!(
        destroyed.load(Ordering::SeqCst),
        "log::LogSinkHandler が解放されていません"
    );
}

#[test]
fn logging_sink_receives_log_line_ref() {
    let exe = std::env::current_exe().expect("テストバイナリのパスを取得できませんでした");
    let expected = "log sink test message";
    // log::print はグローバルの LoggingConfig へ sink を登録するため、
    // initialize_logging の競合を避けるべくサブプロセスとして実行する。
    let output = std::process::Command::new(&exe)
        .arg("logging_sink_helper")
        .env("WEBRTC_LOG_SINK_EXPECT", expected)
        .output()
        .expect("サブプロセスの実行に失敗しました");
    assert!(
        output.status.success(),
        "sink がメッセージと重大度を受け取れていません\nstderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn logging_sink_helper() {
    // 検証用ヘルパー。logging_sink_receives_log_line_ref からサブプロセスとして
    // 実行され、sink がメッセージと重大度を受け取れることを検証する。
    struct TestSinkHandler {
        expected: String,
        seen: Arc<Mutex<bool>>,
    }

    impl log::LogSinkHandler for TestSinkHandler {
        fn on_log_message(&self, line: log::LogLineRef<'_>) {
            if line.message().contains(&self.expected) && line.severity() == log::Severity::Info {
                *self.seen.lock().expect("seen のロックに失敗しました") = true;
            }
        }
    }

    let expected = std::env::var("WEBRTC_LOG_SINK_EXPECT").unwrap_or_default();
    // このヘルパーは logging_sink_receives_log_line_ref からのみサブプロセスと
    // して実行される。テスト本体として直接実行された場合（グローバルの
    // LoggingConfig が別のテストで既に初期化済みで、検証が意味を持たない場合）
    // は何もせず成功とする。
    if expected.is_empty() {
        return;
    }
    let seen = Arc::new(Mutex::new(false));
    let mut config = log::LoggingConfig::new();
    config.set_min_severity(log::Severity::Info);
    config.set_debug_severity(log::Severity::Info);
    config.add_sink(log::LogSink::new_with_handler(Box::new(TestSinkHandler {
        expected: expected.clone(),
        seen: seen.clone(),
    })));
    if !log::initialize_logging(config) {
        panic!("logging_sink_helper: initialize_logging が失敗しました");
    }
    log::print(log::Severity::Info, "webrtc-c", 0, &expected);
    assert!(
        *seen.lock().expect("seen のロックに失敗しました"),
        "sink がメッセージを受け取っていません"
    );
}

#[test]
fn logging_sink_receives_concurrent_log_lines() {
    let exe = std::env::current_exe().expect("テストバイナリのパスを取得できませんでした");
    // log::print はグローバルの LoggingConfig へ sink を登録するため、
    // initialize_logging の競合を避けるべくサブプロセスとして実行する。
    let output = std::process::Command::new(&exe)
        .arg("logging_sink_concurrent_helper")
        .env("WEBRTC_LOG_SINK_CONCURRENT", "1")
        .output()
        .expect("サブプロセスの実行に失敗しました");
    assert!(
        output.status.success(),
        "複数スレッドからの sink 呼び出しで全件を受け取れていません\nstderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn logging_sink_concurrent_helper() {
    // 検証用ヘルパー。logging_sink_receives_concurrent_log_lines から
    // サブプロセスとして実行され、複数スレッドから同時に log::print を呼んでも
    // 同じ sink が全件を受け取ることを検証する。sink の on_log_message は
    // 同時に呼ばれ得るため &self で呼ばれ、件数は AtomicUsize で数える。
    const THREADS: usize = 8;
    const LINES_PER_THREAD: usize = 64;
    const MARKER: &str = "concurrent sink test message";

    struct TestSinkHandler {
        received: Arc<AtomicUsize>,
    }

    impl log::LogSinkHandler for TestSinkHandler {
        fn on_log_message(&self, line: log::LogLineRef<'_>) {
            // 同じプロセスで出る他のログと区別するため、このテストが出力した
            // メッセージだけを数える。
            if line.message().contains(MARKER) {
                self.received.fetch_add(1, Ordering::SeqCst);
            }
        }
    }

    // このヘルパーは logging_sink_receives_concurrent_log_lines からのみ
    // サブプロセスとして実行される。テスト本体として直接実行された場合
    // （グローバルの LoggingConfig が別のテストで既に初期化済みで、検証が
    // 意味を持たない場合）は何もせず成功とする。
    if std::env::var("WEBRTC_LOG_SINK_CONCURRENT").is_err() {
        return;
    }
    let received = Arc::new(AtomicUsize::new(0));
    let mut config = log::LoggingConfig::new();
    config.set_min_severity(log::Severity::Info);
    config.set_debug_severity(log::Severity::Info);
    config.add_sink(log::LogSink::new_with_handler(Box::new(TestSinkHandler {
        received: received.clone(),
    })));
    if !log::initialize_logging(config) {
        panic!("logging_sink_concurrent_helper: initialize_logging が失敗しました");
    }

    // 全スレッドで一斉に出力し、sink への同時呼び出しを発生させる。
    let threads: Vec<_> = (0..THREADS)
        .map(|i| {
            std::thread::spawn(move || {
                for j in 0..LINES_PER_THREAD {
                    log::print(
                        log::Severity::Info,
                        "webrtc-c",
                        0,
                        &format!("{MARKER} thread={i} line={j}"),
                    );
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().expect("スレッドの join に失敗しました");
    }

    assert_eq!(
        received.load(Ordering::SeqCst),
        THREADS * LINES_PER_THREAD,
        "sink が受け取った件数が出力した件数と一致しません"
    );
}

#[test]
fn thread_blocking_call_runs() {
    let mut thread = Thread::new();
    assert!(thread.start());
    let result = thread.blocking_call(|| 42);
    assert_eq!(result, 42);

    // () 戻り値のパスも通す
    thread.blocking_call(|| {});
    thread.stop();
}

#[test]
fn thread_start_returns_true() {
    // スレッド起動が成功すれば true を返すことを検証する。
    // false になる再現経路は libwebrtc 実装依存のため、正常系のみ確認する。
    let mut thread = Thread::new();
    assert!(thread.start());
    thread.stop();
}

#[test]
fn thread_quit_runs() {
    // quit 後も stop が例外なく実行できることを確認する。
    // libwebrtc の Stop は Quit + Join のため、quit 済みでも安全に実行できる。
    let mut thread = Thread::new();
    assert!(thread.start());
    thread.quit();
    thread.stop();
}

#[test]
fn thread_is_quitting_reflects_state() {
    // 起動直後は停止中ではない
    let mut thread = Thread::new();
    assert!(thread.start());
    assert!(
        !thread.is_quitting(),
        "起動直後のスレッドが停止中になっています"
    );

    // quit 後は停止中になる
    thread.quit();
    assert!(
        thread.is_quitting(),
        "quit 後のスレッドが停止中になっていません"
    );

    // stop 後も停止中になる
    thread.stop();
    assert!(
        thread.is_quitting(),
        "stop 後のスレッドが停止中になっていません"
    );

    // 停止したスレッドを再度 start すると停止状態が解除される
    assert!(thread.start());
    assert!(
        !thread.is_quitting(),
        "再開したスレッドが停止中になっています"
    );
    thread.stop();
}

#[test]
#[cfg(not(feature = "debug-build"))]
#[should_panic(expected = "the thread is not running")]
fn thread_blocking_call_after_stop_panics() {
    // 停止中のスレッドへの blocking_call は契約違反であり、クロージャは実行されない。
    // 未実行を成功と区別できないため panic する。デバッグビルドの libwebrtc では RTC_DCHECK で
    // 異常終了するため、リリースビルドの libwebrtc を使う構成でのみ確認する。
    let mut thread = Thread::new();
    assert!(thread.start());
    thread.stop();
    thread.blocking_call(|| 42);

    // panic するためここには到達しない。到達した場合は panic しなかったことになる。
    assert!(thread.is_quitting());
}

#[test]
fn thread_sleep_ms_runs() {
    assert!(Thread::sleep_ms(1));
}

#[test]
fn builtin_audio_factories_create() {
    let dec = AudioDecoderFactory::builtin();
    assert!(!dec.as_ptr().is_null());
    let enc = AudioEncoderFactory::builtin();
    assert!(!enc.as_ptr().is_null());

    // AudioProcessingBuilder も生成確認する。
    let apb = AudioProcessingBuilder::new_builtin();
    assert!(!apb.as_ptr().is_null());

    // PeerConnectionFactoryDependencies を組み立てて EnableMedia まで呼ぶ。
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps = create_deps(&network, &signaling, &env);
    deps.set_audio_encoder_factory(&enc);
    deps.set_audio_decoder_factory(&dec);
    deps.set_audio_processing_builder(apb);
    deps.enable_media();
    assert!(!deps.as_ptr().is_null());
}

#[test]
fn audio_device_module_recording_device_name_roundtrip() {
    struct TestAudioDeviceModuleHandler {
        name: String,
        guid: String,
    }

    impl AudioDeviceModuleHandler for TestAudioDeviceModuleHandler {
        fn init(&mut self) -> i32 {
            0
        }

        fn recording_devices(&mut self) -> i16 {
            1
        }

        fn recording_device_name(&mut self, index: u16) -> Option<(String, String)> {
            if index == 0 {
                Some((self.name.clone(), self.guid.clone()))
            } else {
                None
            }
        }
    }

    fn make_ascii_string(len: usize) -> String {
        (0..len).map(|i| (b'a' + (i % 26) as u8) as char).collect()
    }

    let mut thread = Thread::new();
    assert!(thread.start(), "スレッドの起動に失敗しました");
    let lengths = [0usize, 1, 2, 3, 7, 31, 63, 64];
    for &len in &lengths {
        let name = make_ascii_string(len);
        let guid = make_ascii_string(64usize.saturating_sub(len));
        let expected_name = name.clone();
        let expected_guid = guid.clone();
        let adm = unsafe {
            AudioDeviceModule::new_with_handler(
                &thread,
                Box::new(TestAudioDeviceModuleHandler { name, guid }),
            )
        };
        adm.init().expect("AudioDeviceModule::init が失敗しました");
        assert_eq!(adm.recording_devices(), 1);
        let (got_name, got_guid) = adm
            .recording_device_name(0)
            .expect("recording_device_name が失敗しました");
        assert_eq!(got_name, expected_name);
        assert_eq!(got_guid, expected_guid);
    }
    thread.stop();
}

#[test]
fn audio_device_module_handler_requires_only_send() {
    // AudioDeviceModuleHandler は Send だけを要求し、Sync は要求しない。Cell<i32> は Send だが
    // Sync ではないため、Sync を要求していたらこの実装はコンパイルできない。これにより bound が
    // Send だけであることを型で確認する。
    struct NotSyncHandler {
        count: Cell<i32>,
    }

    impl AudioDeviceModuleHandler for NotSyncHandler {
        // &mut self で呼ばれるため、ハンドラは状態を直接更新できる。
        fn recording_devices(&mut self) -> i16 {
            self.count.set(self.count.get() + 1);
            self.count.get() as i16
        }
    }

    let mut thread = Thread::new();
    assert!(thread.start(), "スレッドの起動に失敗しました");
    let adm = unsafe {
        AudioDeviceModule::new_with_handler(
            &thread,
            Box::new(NotSyncHandler {
                count: Cell::new(0),
            }),
        )
    };
    // 呼び出しごとに trampoline が &mut self でハンドラを呼ぶため、状態が保持される。
    assert_eq!(adm.recording_devices(), 1);
    assert_eq!(adm.recording_devices(), 2);
}

#[test]
fn audio_device_module_runs_calls_on_its_thread() {
    // 呼び出し元のスレッド ID と、ハンドラが呼ばれたスレッド ID が異なることを確認する。
    let caller = std::thread::current().id();
    let called = Arc::new(Mutex::new(Vec::new()));

    struct RecordingThreadHandler {
        called: Arc<Mutex<Vec<std::thread::ThreadId>>>,
    }

    impl AudioDeviceModuleHandler for RecordingThreadHandler {
        fn init(&mut self) -> i32 {
            self.called
                .lock()
                .expect("ロックに失敗しました")
                .push(std::thread::current().id());
            0
        }

        fn recording_devices(&mut self) -> i16 {
            self.called
                .lock()
                .expect("ロックに失敗しました")
                .push(std::thread::current().id());
            1
        }

        fn recording_device_name(&mut self, index: u16) -> Option<(String, String)> {
            self.called
                .lock()
                .expect("ロックに失敗しました")
                .push(std::thread::current().id());
            if index == 0 {
                Some((String::from("mic"), String::from("guid")))
            } else {
                None
            }
        }
    }

    let mut thread = Thread::new();
    assert!(thread.start(), "スレッドの起動に失敗しました");
    let adm = unsafe {
        AudioDeviceModule::new_with_handler(
            &thread,
            Box::new(RecordingThreadHandler {
                called: Arc::clone(&called),
            }),
        )
    };

    // 呼び出し元とは別の、保持したスレッドで実行される。
    adm.init().expect("AudioDeviceModule::init が失敗しました");
    assert_eq!(adm.recording_devices(), 1);
    adm.recording_device_name(0)
        .expect("recording_device_name が失敗しました");

    let called = called.lock().expect("ロックに失敗しました").clone();
    assert_eq!(
        called.len(),
        3,
        "すべての呼び出しがハンドラに届いていません"
    );
    // すべての呼び出しが同じスレッドで実行され、そのスレッドが呼び出し元と異なることを確認する。
    // 同じスレッドであることまで見ないと、別のスレッドに紐付いても検出できない。
    let first = called[0];
    assert_ne!(
        first, caller,
        "ADM のメソッドが呼び出し元のスレッドで実行されました"
    );
    for id in &called {
        assert_eq!(
            *id, first,
            "ADM のメソッドが保持したスレッドとは別のスレッドで実行されました"
        );
    }
}

#[test]
fn audio_device_module_send_and_sync() {
    // AudioDeviceModule は Send + Sync であり、この関数がコンパイルできることがその確認になる。
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<AudioDeviceModule>();

    // 呼び出し回数を数え、複数スレッドからの呼び出しがすべて実行されたことを確認する。
    struct CountingHandler {
        calls: Arc<AtomicUsize>,
    }

    impl AudioDeviceModuleHandler for CountingHandler {
        fn recording_devices(&mut self) -> i16 {
            self.calls.fetch_add(1, Ordering::SeqCst);
            1
        }
    }

    let calls = Arc::new(AtomicUsize::new(0));
    let mut thread = Thread::new();
    assert!(thread.start(), "スレッドの起動に失敗しました");
    let adm = Arc::new(unsafe {
        AudioDeviceModule::new_with_handler(
            &thread,
            Box::new(CountingHandler {
                calls: Arc::clone(&calls),
            }),
        )
    });

    // Mutex を挟まずに、複数のスレッドから同じ ADM を共有して呼び出す。
    let mut handles = Vec::new();
    for _ in 0..4 {
        let adm = Arc::clone(&adm);
        handles.push(std::thread::spawn(move || adm.recording_devices()));
    }
    for handle in handles {
        assert_eq!(
            handle.join().expect("スレッドの join に失敗しました"),
            1,
            "共有した ADM の呼び出し結果が不正です"
        );
    }
    assert_eq!(
        calls.load(Ordering::SeqCst),
        4,
        "複数スレッドからの呼び出しがすべてハンドラに届いていません"
    );
}

#[test]
fn peer_connection_factory_dependencies_accepts_matching_network_thread() {
    // ADM が保持するスレッドと network thread が一致していれば依存を生成できる。
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    assert!(network.start(), "スレッドの起動に失敗しました");
    assert!(signaling.start(), "スレッドの起動に失敗しました");

    let env = Environment::new();
    let adm = create_dummy_audio_device_module(&network, &env);
    let _deps =
        PeerConnectionFactoryDependencies::from_params(PeerConnectionFactoryDependenciesParams {
            network_thread: &network,
            signaling_thread: &signaling,
            adm: Some(adm),
        });
}

#[test]
#[should_panic(expected = "params.adm must run on the thread params.network_thread points to")]
fn peer_connection_factory_dependencies_rejects_mismatched_network_thread() {
    // ADM が保持するスレッドと network thread が食い違う場合は panic する。
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    let mut other = Thread::new();
    assert!(network.start(), "スレッドの起動に失敗しました");
    assert!(signaling.start(), "スレッドの起動に失敗しました");
    assert!(other.start(), "スレッドの起動に失敗しました");

    let env = Environment::new();
    let adm = create_dummy_audio_device_module(&other, &env);
    let _deps =
        PeerConnectionFactoryDependencies::from_params(PeerConnectionFactoryDependenciesParams {
            network_thread: &network,
            signaling_thread: &signaling,
            adm: Some(adm),
        });
}

#[test]
#[cfg(not(feature = "debug-build"))]
#[should_panic(expected = "the thread is not running")]
fn audio_device_module_init_panics_after_thread_stop() {
    // 停止中のスレッドへ送ったメソッドは実行されないため、未実行の結果を成功として返さず
    // panic する。デバッグビルドの libwebrtc では RTC_DCHECK で異常終了するため、リリース
    // ビルドの libwebrtc を使う構成でのみ確認する。
    let mut thread = Thread::new();
    assert!(thread.start(), "スレッドの起動に失敗しました");
    let env = Environment::new();
    let adm = unsafe {
        AudioDeviceModule::new(&thread, &env, AudioDeviceModuleAudioLayer::Dummy)
            .expect("AudioDeviceModule の生成に失敗しました")
    };
    // ADM も停止中のスレッドでは破棄できず panic する。巻き戻し中の drop は panic の二重発生に
    // なって abort するため、ここでは破棄せずにメソッドの panic だけを確認する。
    let adm = ManuallyDrop::new(adm);
    thread.stop();
    let _ = adm.init();
}

#[test]
#[cfg(not(feature = "debug-build"))]
#[should_panic(expected = "the thread is not running")]
fn audio_device_module_recording_devices_panics_after_thread_stop() {
    // 停止中のスレッドへ送ったメソッドは実行されないため、0 を返さず panic する。
    let mut thread = Thread::new();
    assert!(thread.start(), "スレッドの起動に失敗しました");
    let env = Environment::new();
    let adm = unsafe {
        AudioDeviceModule::new(&thread, &env, AudioDeviceModuleAudioLayer::Dummy)
            .expect("AudioDeviceModule の生成に失敗しました")
    };
    // ADM も停止中のスレッドでは破棄できず panic する。巻き戻し中の drop は panic の二重発生に
    // なって abort するため、ここでは破棄せずにメソッドの panic だけを確認する。
    let adm = ManuallyDrop::new(adm);
    thread.stop();
    adm.recording_devices();
}

#[test]
#[cfg(not(feature = "debug-build"))]
#[should_panic(expected = "the thread is not running")]
fn audio_device_module_recording_device_name_panics_after_thread_stop() {
    // 停止中のスレッドへ送ったメソッドは実行されないため、未実行を表すエラーではなく panic
    // する。
    let mut thread = Thread::new();
    assert!(thread.start(), "スレッドの起動に失敗しました");
    let env = Environment::new();
    let adm = unsafe {
        AudioDeviceModule::new(&thread, &env, AudioDeviceModuleAudioLayer::Dummy)
            .expect("AudioDeviceModule の生成に失敗しました")
    };
    // ADM も停止中のスレッドでは破棄できず panic する。巻き戻し中の drop は panic の二重発生に
    // なって abort するため、ここでは破棄せずにメソッドの panic だけを確認する。
    let adm = ManuallyDrop::new(adm);
    thread.stop();
    let _ = adm.recording_device_name(0);
}

#[test]
#[cfg(not(feature = "debug-build"))]
#[should_panic(expected = "the thread is not running")]
fn audio_device_module_set_recording_device_panics_after_thread_stop() {
    // 停止中のスレッドへ送ったメソッドは実行されないため、成功として返さず panic する。
    let mut thread = Thread::new();
    assert!(thread.start(), "スレッドの起動に失敗しました");
    let env = Environment::new();
    let adm = unsafe {
        AudioDeviceModule::new(&thread, &env, AudioDeviceModuleAudioLayer::Dummy)
            .expect("AudioDeviceModule の生成に失敗しました")
    };
    // ADM も停止中のスレッドでは破棄できず panic する。巻き戻し中の drop は panic の二重発生に
    // なって abort するため、ここでは破棄せずにメソッドの panic だけを確認する。
    let adm = ManuallyDrop::new(adm);
    thread.stop();
    let _ = adm.set_recording_device(0);
}

/// ADM が破棄されたことをハンドラの破棄で観測するためのハンドラ。
///
/// `AudioDeviceModule::new_with_handler` が設定する `OnDestroy` は `destroy_handler` を
/// 通してハンドラの `Box` を破棄するため、ハンドラの `Drop` は ADM の破棄と同じ回数だけ
/// 呼ばれる。参照カウントを読む C API は無いので、これを ADM の破棄の観測点にする。
///
/// `count` は `recording_devices` の呼び出し回数であり、取り込んだハンドルが生きた
/// ハンドラへ到達できていることの確認に使う。
struct TestDestroyCountingHandler {
    destroyed: Arc<AtomicUsize>,
    count: i32,
}

impl Drop for TestDestroyCountingHandler {
    fn drop(&mut self) {
        self.destroyed.fetch_add(1, Ordering::SeqCst);
    }
}

impl AudioDeviceModuleHandler for TestDestroyCountingHandler {
    fn recording_devices(&mut self) -> i16 {
        self.count += 1;
        self.count as i16
    }
}

#[test]
fn audio_device_module_from_refcounted_ptr_shares_adm_after_add_ref() {
    let mut thread = Thread::new();
    assert!(thread.start(), "スレッドの起動に失敗しました");
    let destroyed = Arc::new(AtomicUsize::new(0));
    let adm = unsafe {
        AudioDeviceModule::new_with_handler(
            &thread,
            Box::new(TestDestroyCountingHandler {
                destroyed: Arc::clone(&destroyed),
                count: 0,
            }),
        )
    };

    // 借用中のポインタを共有するため、呼び出し側で参照カウントを 1 増やしてから渡す。
    // Safety: ここでは ADM の生成と利用を同一スレッドで行う。
    let raw_ref = NonNull::new(unsafe { adm.as_refcounted_ptr() })
        .expect("AudioDeviceModule のポインタが null になりました");
    unsafe { ffi::webrtc_AudioDeviceModule_AddRef(adm.as_ptr()) };
    let shared = unsafe { AudioDeviceModule::from_refcounted_ptr(&thread, raw_ref) };
    assert_eq!(
        shared.recording_devices(),
        1,
        "取り込んだハンドルからハンドラに到達できませんでした"
    );

    // 1 つ目のハンドルを drop しても参照が残るため、ADM は破棄されない。
    drop(adm);
    assert_eq!(
        destroyed.load(Ordering::SeqCst),
        0,
        "参照が残っているはずの段階で ADM が破棄されました"
    );
    // 同じハンドラが生きているため、呼び出し回数はそのまま増える。
    assert_eq!(
        shared.recording_devices(),
        2,
        "取り込んだハンドルから同じハンドラに到達できませんでした"
    );

    // 2 つ目のハンドルを drop すると参照が無くなり、1 回だけ破棄される。
    drop(shared);
    assert_eq!(
        destroyed.load(Ordering::SeqCst),
        1,
        "最後の参照を drop したのに ADM が破棄されませんでした"
    );
    thread.stop();
}

#[test]
fn audio_device_module_from_refcounted_ptr_takes_ownership() {
    let mut thread = Thread::new();
    assert!(thread.start(), "スレッドの起動に失敗しました");
    let destroyed = Arc::new(AtomicUsize::new(0));
    let adm = unsafe {
        AudioDeviceModule::new_with_handler(
            &thread,
            Box::new(TestDestroyCountingHandler {
                destroyed: Arc::clone(&destroyed),
                count: 0,
            }),
        )
    };
    // Safety: ここでは ADM の生成と利用を同一スレッドで行う。
    let raw_ref = NonNull::new(unsafe { adm.as_refcounted_ptr() })
        .expect("AudioDeviceModule のポインタが null になりました");
    // 所有権付きの取り込みへ参照 1 つ分を渡すため、adm は drop せずに参照を手放す。
    std::mem::forget(adm);

    // 参照カウントを増やさずに取り込み、取り込んだハンドルが唯一の参照になる。
    let owned = unsafe { AudioDeviceModule::from_refcounted_ptr(&thread, raw_ref) };
    assert_eq!(
        destroyed.load(Ordering::SeqCst),
        0,
        "取り込み直後に ADM が破棄されました"
    );
    assert_eq!(
        owned.recording_devices(),
        1,
        "取り込んだハンドルからハンドラに到達できませんでした"
    );

    // 唯一の参照を drop したので 1 回だけ破棄される。参照が余分に残っていれば破棄されない。
    drop(owned);
    assert_eq!(
        destroyed.load(Ordering::SeqCst),
        1,
        "唯一の参照を drop したのに ADM が破棄されませんでした"
    );
    thread.stop();
}

/// ADM が破棄されたスレッドを記録するハンドラ。
struct TestDestroyThreadHandler {
    destroyed_on: Arc<Mutex<Vec<std::thread::ThreadId>>>,
}

impl Drop for TestDestroyThreadHandler {
    fn drop(&mut self) {
        self.destroyed_on
            .lock()
            .expect("ロックに失敗しました")
            .push(std::thread::current().id());
    }
}

impl AudioDeviceModuleHandler for TestDestroyThreadHandler {}

#[test]
fn audio_device_module_drop_on_other_thread_releases_on_its_thread() {
    // ADM を生成したスレッドとは別のスレッドで最後のハンドルを drop しても、破棄は ADM が
    // メソッドを実行するスレッドで行われる。
    let mut thread = Thread::new();
    assert!(thread.start(), "スレッドの起動に失敗しました");
    let destroyed_on = Arc::new(Mutex::new(Vec::new()));
    let adm = unsafe {
        AudioDeviceModule::new_with_handler(
            &thread,
            Box::new(TestDestroyThreadHandler {
                destroyed_on: Arc::clone(&destroyed_on),
            }),
        )
    };

    // 別のスレッドでハンドルを drop する。ハンドラの破棄がメインスレッドで起きていれば、
    // 解放が ADM のスレッドで行われていないことになる。
    let main_thread = std::thread::current().id();
    std::thread::spawn(move || drop(adm))
        .join()
        .expect("drop するスレッドの実行に失敗しました");

    // 破棄されたスレッドが ADM のメソッドを実行するスレッドそのものであることを確認する。
    let adm_thread = thread.blocking_call(|| std::thread::current().id());
    let destroyed_on = destroyed_on.lock().expect("ロックに失敗しました").clone();
    assert_eq!(
        destroyed_on.len(),
        1,
        "ADM が破棄されなかったか、複数回破棄されました"
    );
    assert_ne!(
        destroyed_on[0], main_thread,
        "ADM が drop したスレッドで破棄されました"
    );
    assert_eq!(
        destroyed_on[0], adm_thread,
        "ADM がメソッドを実行するスレッドとは別のスレッドで破棄されました"
    );

    thread.stop();
}

#[test]
fn audio_parameters_unique_roundtrip() {
    let raw = unsafe { ffi::webrtc_AudioParameters_new(48_000, 2, 480) };
    assert!(!raw.is_null());
    let params = unsafe { ffi::webrtc_AudioParameters_unique_get(raw) };
    assert!(!params.is_null());
    assert_eq!(
        unsafe { ffi::webrtc_AudioParameters_get_sample_rate(params) },
        48_000
    );
    assert_eq!(
        unsafe { ffi::webrtc_AudioParameters_get_channels(params) },
        2
    );
    assert_eq!(
        unsafe { ffi::webrtc_AudioParameters_get_frames_per_buffer(params) },
        480
    );
    unsafe { ffi::webrtc_AudioParameters_unique_delete(raw) };
}

#[test]
fn audio_device_module_stats_unique_roundtrip() {
    let raw = unsafe { ffi::webrtc_AudioDeviceModule_Stats_new(1.25, 12, 3.5, 0.75, 999) };
    assert!(!raw.is_null());
    let stats = unsafe { ffi::webrtc_AudioDeviceModule_Stats_unique_get(raw) };
    assert!(!stats.is_null());
    assert_eq!(
        unsafe { ffi::webrtc_AudioDeviceModule_Stats_get_synthesized_samples_duration_s(stats) },
        1.25
    );
    assert_eq!(
        unsafe { ffi::webrtc_AudioDeviceModule_Stats_get_synthesized_samples_events(stats) },
        12
    );
    assert_eq!(
        unsafe { ffi::webrtc_AudioDeviceModule_Stats_get_total_samples_duration_s(stats) },
        3.5
    );
    assert_eq!(
        unsafe { ffi::webrtc_AudioDeviceModule_Stats_get_total_playout_delay_s(stats) },
        0.75
    );
    assert_eq!(
        unsafe { ffi::webrtc_AudioDeviceModule_Stats_get_total_samples_count(stats) },
        999
    );
    unsafe { ffi::webrtc_AudioDeviceModule_Stats_unique_delete(raw) };
}

#[test]
fn audio_device_module_get_stats_returns_unique() {
    struct TestAudioDeviceModuleGetStatsHandler;

    impl AudioDeviceModuleHandler for TestAudioDeviceModuleGetStatsHandler {
        fn get_stats(&self) -> Option<AudioDeviceModuleStats> {
            Some(AudioDeviceModuleStats::new(1.0, 2, 3.0, 4.0, 5))
        }
    }

    let mut thread = Thread::new();
    assert!(thread.start(), "スレッドの起動に失敗しました");
    let adm = unsafe {
        AudioDeviceModule::new_with_handler(&thread, Box::new(TestAudioDeviceModuleGetStatsHandler))
    };
    let mut out_stats: *mut ffi::webrtc_AudioDeviceModule_Stats_unique = std::ptr::null_mut();
    // Safety: ここでは ADM の生成と利用を同一スレッドで行う。
    let ret = unsafe { ffi::webrtc_AudioDeviceModule_GetStats(adm.as_ptr(), &mut out_stats) };
    assert_eq!(ret, 1);
    assert!(!out_stats.is_null());
    let stats = unsafe { ffi::webrtc_AudioDeviceModule_Stats_unique_get(out_stats) };
    assert!(!stats.is_null());
    assert_eq!(
        unsafe { ffi::webrtc_AudioDeviceModule_Stats_get_synthesized_samples_duration_s(stats) },
        1.0
    );
    assert_eq!(
        unsafe { ffi::webrtc_AudioDeviceModule_Stats_get_synthesized_samples_events(stats) },
        2
    );
    assert_eq!(
        unsafe { ffi::webrtc_AudioDeviceModule_Stats_get_total_samples_duration_s(stats) },
        3.0
    );
    assert_eq!(
        unsafe { ffi::webrtc_AudioDeviceModule_Stats_get_total_playout_delay_s(stats) },
        4.0
    );
    assert_eq!(
        unsafe { ffi::webrtc_AudioDeviceModule_Stats_get_total_samples_count(stats) },
        5
    );
    unsafe { ffi::webrtc_AudioDeviceModule_Stats_unique_delete(out_stats) };
}

#[test]
fn audio_device_module_get_stats_none_returns_zero() {
    let mut thread = Thread::new();
    assert!(thread.start(), "スレッドの起動に失敗しました");
    let adm = unsafe { AudioDeviceModule::new_with_handler(&thread, Box::new(NoopHandler)) };
    let mut out_stats: *mut ffi::webrtc_AudioDeviceModule_Stats_unique = std::ptr::null_mut();
    // Safety: ここでは ADM の生成と利用を同一スレッドで行う。
    let ret = unsafe { ffi::webrtc_AudioDeviceModule_GetStats(adm.as_ptr(), &mut out_stats) };
    assert_eq!(ret, 0);
    assert!(out_stats.is_null());
}

#[test]
fn adapted_video_track_source() {
    let src = AdaptedVideoTrackSource::new();
    let adapted = src.adapt_frame(640, 480, 1_000_000);
    // applied が false の場合でもサイズ情報が得られることを確認する。
    assert!(adapted.size.adapted_width >= 0);
    assert!(adapted.size.adapted_height >= 0);

    let buf = I420Buffer::new(2, 2);
    let frame_buffer = buf.cast_to_video_frame_buffer();
    let frame = VideoFrame::builder(&frame_buffer)
        .set_timestamp_us(2_000_000)
        .set_timestamp_rtp(0)
        .build();
    src.on_frame(&frame);
}

#[test]
fn peer_connection_factory_and_capabilities() {
    let dec = AudioDecoderFactory::builtin();
    let enc = AudioEncoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();

    // PeerConnectionFactoryDependencies を組み立てる。スレッドのライフサイクルはここで管理する。
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps = create_deps(&network, &signaling, &env);
    deps.set_audio_encoder_factory(&enc);
    deps.set_audio_decoder_factory(&dec);
    deps.set_audio_processing_builder(apb);
    let event_log = RtcEventLogFactory::new();
    deps.set_event_log_factory(event_log);
    deps.enable_media();

    // Factory を生成し、オプションと RTP 能力を取得する。
    let (factory, context) = PeerConnectionFactory::create_modular_with_context(deps)
        .expect("PeerConnectionFactory と ConnectionContext の生成に失敗しました");
    let mut opts = PeerConnectionFactoryOptions::new();
    opts.set_disable_encryption(false);
    let dtls12 = unsafe { ffi::webrtc_SSL_PROTOCOL_DTLS_12 };
    opts.set_ssl_max_version(dtls12);
    factory.set_options(&opts);

    let network_manager = context.default_network_manager();
    let socket_factory = context.default_socket_factory();
    assert!(!network_manager.as_ptr().is_null());
    assert!(!socket_factory.as_ptr().is_null());

    let mut caps = factory.get_rtp_sender_capabilities(MediaType::Audio);
    assert!(caps.codec_len() >= 0);
    let codecs = caps.codecs();
    assert_eq!(codecs.len() as i32, caps.codec_len());
    if !codecs.is_empty() {
        let first = codecs.get(0).expect("先頭 codec の取得に失敗しました");
        assert!(first.name().is_ok());
    }

    // codecs_mut() から取得した可変ハンドルで書き換えられることを確認する。
    let codecs_len_before = caps.codecs().len();
    {
        let mut codecs = caps.codecs_mut();
        codecs.resize(codecs_len_before + 1);
        assert_eq!(codecs.len(), codecs_len_before + 1);
    }
    // 書き換えが所有型に反映されていることを確認する。
    assert_eq!(caps.codecs().len(), codecs_len_before + 1);
}

#[test]
fn rtc_configuration_and_ice_server() {
    let mut config = PeerConnectionRtcConfiguration::new();
    config.set_type(IceTransportsType::Relay);
    let mut server = IceServer::new();
    assert_eq!(server.urls_len(), 0);
    server.set_username("user");
    server.set_password("pass");
    server.set_tls_cert_policy(TlsCertPolicy::InsecureNoCheck);
    server.add_url("stun:192.0.2.1:3478");
    assert_eq!(server.urls_len(), 1);
    server.add_url("turn:192.0.2.2:3478?transport=udp");
    assert_eq!(server.urls_len(), 2);

    let servers_len_before = config.servers().len();
    {
        let mut servers = config.servers_mut();
        servers.push(&server);
        assert_eq!(servers.len(), servers_len_before + 1);
    }
    // 書き換えが所有型に反映されていることを確認する。
    assert_eq!(config.servers().len(), servers_len_before + 1);

    // 所有ベクタでも同じ挙動になることを確認しておく。
    let mut owned = IceServerVector::new(0);
    let len_before = owned.len();
    owned.push(&server);
    assert_eq!(owned.len(), len_before + 1);
}

#[test]
fn ice_server_vector_get_mut_and_set() {
    let mut vec = IceServerVector::new(0);
    let mut server = IceServer::new();
    server.add_url("stun:192.0.2.1:3478");
    vec.push(&server);

    // 所有型の get_mut で取得したハンドル越しに要素を書き換えられることを確認する。
    {
        let mut element = vec.get_mut(0).expect("要素が存在する想定");
        element.add_url("turn:192.0.2.2:3478?transport=udp");
        assert_eq!(element.urls_len(), 2);
    }
    // 書き換えがベクタ本体に反映されていることを確認する。
    assert_eq!(vec.get(0).expect("要素が存在する想定").urls_len(), 2);

    // 所有型の set で要素を丸ごと差し替えられることを確認する。
    let mut replacement = IceServer::new();
    replacement.add_url("stun:192.0.2.3:3478");
    assert!(vec.set(0, &replacement));
    assert_eq!(vec.get(0).expect("要素が存在する想定").urls_len(), 1);

    // IceServerVectorRefMut 経由でも同じ要素を書き換えられることを確認する。
    {
        let mut borrowed = vec.as_mut();
        let mut element = borrowed.get_mut(0).expect("要素が存在する想定");
        element.add_url("stun:192.0.2.4:3478");
        assert_eq!(element.urls_len(), 2);
    }
    assert_eq!(vec.get(0).expect("要素が存在する想定").urls_len(), 2);

    // IceServerVectorRefMut 経由でも要素を丸ごと差し替えられることを確認する。
    assert!(vec.as_mut().set(0, &replacement));
    assert_eq!(vec.get(0).expect("要素が存在する想定").urls_len(), 1);

    // 範囲外の index では None / false を返すことを確認する。
    assert!(vec.get_mut(1).is_none());
    assert!(!vec.set(1, &replacement));
    assert!(vec.as_mut().get_mut(1).is_none());
    assert!(!vec.as_mut().set(1, &replacement));
}

#[test]
fn rtc_configuration_cpu_adaptation_round_trip() {
    let mut config = PeerConnectionRtcConfiguration::new();

    // 既定値は libwebrtc の既定値 (有効) がそのまま見えることを確認する。
    assert!(
        config.cpu_adaptation(),
        "生成直後の cpu_adaptation が true ではありません"
    );

    // 無効にすると false が見えることを確認する。
    config.set_cpu_adaptation(false);
    assert!(
        !config.cpu_adaptation(),
        "set_cpu_adaptation(false) 後の cpu_adaptation が false ではありません"
    );

    // 有効に戻すと true に戻ることを確認する。
    config.set_cpu_adaptation(true);
    assert!(
        config.cpu_adaptation(),
        "set_cpu_adaptation(true) 後の cpu_adaptation が true ではありません"
    );
}

// jitter buffer の getter / setter が設定値をそのまま往復できることを確認する。
// 既定値は libwebrtc の RTCConfiguration に依存するため、ここでは固定しない。
#[test]
fn rtc_configuration_audio_jitter_buffer_round_trip() {
    let mut config = PeerConnectionRtcConfiguration::new();

    // 設定した値がそのまま取得できることを確認する。
    config.set_audio_jitter_buffer_max_packets(123);
    config.set_audio_jitter_buffer_fast_accelerate(true);
    config.set_audio_jitter_buffer_min_delay_ms(250);
    assert_eq!(config.audio_jitter_buffer_max_packets(), 123);
    assert!(config.audio_jitter_buffer_fast_accelerate());
    assert_eq!(config.audio_jitter_buffer_min_delay_ms(), 250);

    // 20 未満の値も RTCConfiguration の生値として保持され、getter はその値を返す。
    // NetEq での実際の扱いは libwebrtc の実装に従う。
    config.set_audio_jitter_buffer_max_packets(10);
    assert_eq!(config.audio_jitter_buffer_max_packets(), 10);
}

// jitter buffer の値が PeerConnection に実際に保持されていることを確認する。
// 生成時と同じ jitter buffer 値を持つ構成は set_configuration に受け入れられ、
// max_packets / fast_accelerate / min_delay_ms のいずれかを変えた構成はエラーになる。
// エラーになることは libwebrtc が生成後の変更を拒否する仕様を利用した確認であり、
// RtcError は種別を公開していないため、エラーになることだけを確認する。
#[test]
fn peer_connection_set_configuration_rejects_audio_jitter_buffer_change() {
    let dec = AudioDecoderFactory::builtin();
    let enc = AudioEncoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps = create_deps(&network, &signaling, &env);
    deps.set_audio_encoder_factory(&enc);
    deps.set_audio_decoder_factory(&dec);
    deps.set_audio_processing_builder(apb);
    deps.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps)
        .expect("PeerConnectionFactory の生成に失敗しました");

    // jitter buffer を設定した構成で PeerConnection を生成する。
    let mut pc_config = PeerConnectionRtcConfiguration::new();
    pc_config.set_audio_jitter_buffer_max_packets(123);
    pc_config.set_audio_jitter_buffer_fast_accelerate(true);
    pc_config.set_audio_jitter_buffer_min_delay_ms(250);
    let observer = PeerConnectionObserver::new_with_handler(Box::new(NoopHandler));
    let pc_deps = PeerConnectionDependencies::new(&observer);
    let pc = PeerConnection::create(&factory, &pc_config, pc_deps)
        .expect("PeerConnection の生成に失敗しました");

    // 生成時と同じ jitter buffer 値を設定した構成なら set_configuration は成功する。
    let same_config = {
        let mut config = PeerConnectionRtcConfiguration::new();
        config.set_audio_jitter_buffer_max_packets(123);
        config.set_audio_jitter_buffer_fast_accelerate(true);
        config.set_audio_jitter_buffer_min_delay_ms(250);
        config
    };
    pc.set_configuration(&same_config)
        .expect("生成時と同じ jitter buffer 値の set_configuration が失敗しました");

    // jitter buffer の値だけを変えた構成は PeerConnection の生成後に変更できないためエラーになる。
    // RtcError は種別を公開していないため、エラーになることだけを確認する。
    for (max_packets, fast_accelerate, min_delay_ms) in
        [(124, true, 250), (123, false, 250), (123, true, 251)]
    {
        let mut changed_config = PeerConnectionRtcConfiguration::new();
        changed_config.set_audio_jitter_buffer_max_packets(max_packets);
        changed_config.set_audio_jitter_buffer_fast_accelerate(fast_accelerate);
        changed_config.set_audio_jitter_buffer_min_delay_ms(min_delay_ms);
        assert!(
            pc.set_configuration(&changed_config).is_err(),
            "jitter buffer を変更した set_configuration がエラーになりません: \
             max_packets={max_packets}, fast_accelerate={fast_accelerate}, min_delay_ms={min_delay_ms}"
        );
    }
}

#[test]
fn tls_cert_policy_round_trip() {
    assert_eq!(
        TlsCertPolicy::from_raw(TlsCertPolicy::Secure.to_raw()),
        TlsCertPolicy::Secure
    );
    assert_eq!(
        TlsCertPolicy::from_raw(TlsCertPolicy::InsecureNoCheck.to_raw()),
        TlsCertPolicy::InsecureNoCheck
    );
    assert_eq!(
        TlsCertPolicy::from_raw(123456),
        TlsCertPolicy::Unknown(123456)
    );
    assert_eq!(TlsCertPolicy::Unknown(123456).to_raw(), 123456);
}

#[test]
fn create_modular_with_context_returns_default_network_objects() {
    let dec = AudioDecoderFactory::builtin();
    let enc = AudioEncoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();

    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps = create_deps(&network, &signaling, &env);
    deps.set_audio_encoder_factory(&enc);
    deps.set_audio_decoder_factory(&dec);
    deps.set_audio_processing_builder(apb);
    deps.enable_media();

    let (factory, context) = PeerConnectionFactory::create_modular_with_context(deps)
        .expect("PeerConnectionFactory と ConnectionContext の生成に失敗しました");
    let network_manager = context.default_network_manager();
    let socket_factory = context.default_socket_factory();
    assert!(!network_manager.as_ptr().is_null());
    assert!(!socket_factory.as_ptr().is_null());
    assert!(!factory.as_ptr().is_null());
}

#[test]
fn rtp_codec_capability_vector() {
    let mut cap = RtpCodecCapability::new();
    cap.set_kind(MediaType::Audio);
    cap.set_name("opus");
    cap.set_clock_rate(Some(48_000));
    {
        let mut params = cap.parameters_mut();
        params.set("stereo", "1");
        assert!(params.iter().any(|(k, v)| k == "stereo" && v == "1"));
    }

    let mut vec = RtpCodecCapabilityVector::new(0);
    let len_before = vec.len();
    vec.push(&cap.as_ref());
    assert_eq!(vec.len(), len_before + 1);
    vec.resize(2);
    let mut cap2 = RtpCodecCapability::new();
    cap2.set_kind(MediaType::Audio);
    cap2.set_name("PCMU");
    cap2.set_clock_rate(Some(8_000));
    assert!(vec.set(1, &cap2.as_ref()));
    assert_eq!(vec.len(), 2);
    let first = vec.get(0).expect("先頭 codec の取得に失敗しました");
    let second = vec.get(1).expect("2 番目 codec の取得に失敗しました");
    assert_eq!(
        first.name().expect("1 番目 codec 名の取得に失敗しました"),
        "opus"
    );
    assert_eq!(
        second.name().expect("2 番目 codec 名の取得に失敗しました"),
        "PCMU"
    );

    // 借用ハンドル経由の読み取りアクセサを検証する。
    let codec_ref = cap.cast_to_codec();
    assert_eq!(
        codec_ref
            .name()
            .expect("cast_to_codec 経由の codec 名の取得に失敗しました"),
        "opus"
    );
    let codec_parameters = codec_ref.parameters();
    assert!(
        codec_parameters
            .iter()
            .any(|(k, v)| k == "stereo" && v == "1")
    );

    // 所有型の codec でも同じパラメータを読めることを検証する。
    let mut owned_codec = RtpCodec::new();
    owned_codec.parameters_mut().set("stereo", "1");
    let owned_parameters = owned_codec.parameters();
    assert_eq!(owned_parameters.len(), 1);
    assert!(
        owned_parameters
            .iter()
            .any(|(k, v)| k == "stereo" && v == "1")
    );
}

#[test]
fn rtp_codec_capability_vector_get_mut() {
    let mut vec = RtpCodecCapabilityVector::new(0);
    let mut cap = RtpCodecCapability::new();
    cap.set_kind(MediaType::Audio);
    cap.set_name("opus");
    vec.push(&cap.as_ref());

    // 所有型の get_mut で取得したハンドル越しに要素を書き換えられることを確認する。
    {
        let mut element = vec.get_mut(0).expect("要素が存在する想定");
        element.set_name("PCMU");
        element.set_clock_rate(Some(8_000));
        assert_eq!(
            element.name().expect("codec 名の取得に失敗しました"),
            "PCMU"
        );
    }
    // 書き換えがベクタ本体に反映されていることを確認する。
    {
        let element = vec.get(0).expect("要素が存在する想定");
        assert_eq!(
            element.name().expect("codec 名の取得に失敗しました"),
            "PCMU"
        );
        assert_eq!(element.clock_rate(), Some(8_000));
    }

    // RtpCodecCapabilityVectorRefMut 経由でも同じ要素を書き換えられることを確認する。
    {
        let mut borrowed = vec.as_mut();
        let mut element = borrowed.get_mut(0).expect("要素が存在する想定");
        element.set_num_channels(Some(2));
        assert_eq!(element.num_channels(), Some(2));
    }
    assert_eq!(
        vec.get(0).expect("要素が存在する想定").num_channels(),
        Some(2)
    );

    // 範囲外の index では None を返すことを確認する。
    assert!(vec.get_mut(1).is_none());
    assert!(vec.as_mut().get_mut(1).is_none());
}

#[test]
fn rtp_encoding_parameters_and_transceiver_init() {
    let mut codec = RtpCodec::new();
    codec.set_kind(MediaType::Audio);
    codec.set_name("opus");
    codec.set_clock_rate(Some(48_000));
    codec.set_num_channels(Some(2));

    let mut enc = RtpEncodingParameters::new();
    enc.set_rid("f");
    enc.set_ssrc(Some(1234));
    enc.set_max_bitrate_bps(Some(1_500_000));
    enc.set_min_bitrate_bps(Some(100_000));
    enc.set_max_framerate(Some(30.0));
    enc.set_scale_resolution_down_by(Some(2.0));
    let mut resolution = Resolution::new();
    resolution.set_width(960);
    resolution.set_height(540);
    enc.set_scale_resolution_down_to(Some(&resolution));
    enc.set_active(false);
    enc.set_adaptive_ptime(true);
    enc.set_scalability_mode(Some("L1T3"));
    enc.set_codec(Some(&codec));
    assert_eq!(enc.bitrate_priority(), default_bitrate_priority());
    assert_eq!(enc.network_priority(), Priority::Low);
    enc.set_bitrate_priority(4.0);
    enc.set_network_priority(Priority::VeryLow);
    enc.set_request_key_frame(true);
    enc.set_num_temporal_layers(Some(2));
    assert_eq!(enc.bitrate_priority(), 4.0);
    assert_eq!(enc.network_priority(), Priority::VeryLow);
    assert!(enc.request_key_frame());
    assert_eq!(enc.num_temporal_layers(), Some(2));
    enc.set_request_key_frame(false);
    enc.set_num_temporal_layers(None);
    assert!(!enc.request_key_frame());
    assert!(enc.num_temporal_layers().is_none());
    let mid = Priority::Medium;
    assert_eq!(Priority::from_raw(mid.to_raw()), mid);
    let unknown = 123456;
    assert_eq!(Priority::from_raw(unknown), Priority::Unknown(unknown));
    assert_eq!(Priority::Unknown(unknown).to_raw(), unknown);
    enc.set_network_priority(Priority::Unknown(unknown));
    assert_eq!(enc.network_priority(), Priority::Unknown(unknown));
    assert_eq!(enc.rid().expect("rid の取得に失敗しました"), "f");
    assert_eq!(enc.ssrc(), Some(1234));
    assert_eq!(enc.max_bitrate_bps(), Some(1_500_000));
    assert_eq!(enc.min_bitrate_bps(), Some(100_000));
    assert_eq!(enc.max_framerate(), Some(30.0));
    assert_eq!(enc.scale_resolution_down_by(), Some(2.0));
    let got_resolution = enc
        .scale_resolution_down_to()
        .expect("scale_resolution_down_to の取得に失敗しました");
    assert_eq!(got_resolution.width(), 960);
    assert_eq!(got_resolution.height(), 540);
    assert!(!enc.active());
    assert!(enc.adaptive_ptime());
    assert_eq!(
        enc.scalability_mode()
            .expect("scalability_mode の取得に失敗しました")
            .expect("scalability_mode が未設定でした"),
        "L1T3".to_string()
    );
    let enc_codec = enc.codec().expect("codec の取得に失敗しました");
    assert_eq!(
        enc_codec.name().expect("codec 名の取得に失敗しました"),
        "opus"
    );
    assert_eq!(enc_codec.clock_rate(), Some(48_000));
    assert_eq!(enc_codec.num_channels(), Some(2));

    // codec_mut() で encoding parameters が保持する codec を直接書き換えられることを検証する。
    {
        let mut enc_mut = enc.as_mut();
        let mut enc_codec_mut = enc_mut.codec_mut().expect("codec_mut の取得に失敗しました");
        enc_codec_mut.set_num_channels(Some(1));
        enc_codec_mut.parameters_mut().set("profile-id", "0");
        // 可変ハンドルは読み取りアクセサも転送メソッドとして持つ。
        assert_eq!(enc_codec_mut.parameters().len(), 1);
        assert!(
            enc_codec_mut
                .as_ref()
                .parameters()
                .iter()
                .any(|(k, v)| k == "profile-id" && v == "0")
        );
    }
    assert_eq!(
        enc.codec()
            .expect("codec の取得に失敗しました")
            .num_channels(),
        Some(1)
    );
    // 書き換えたのは enc が保持するコピーだけなので、元の codec は変わらない。
    assert_eq!(codec.num_channels(), Some(2));
    // clock_rate / num_channels を None に戻せば getter が None に戻ることを検証する
    codec.set_clock_rate(None);
    codec.set_num_channels(None);
    assert_eq!(codec.clock_rate(), None);
    assert_eq!(codec.num_channels(), None);
    enc.set_scalability_mode(None);
    assert!(
        enc.scalability_mode()
            .expect("scalability_mode の取得に失敗しました")
            .is_none()
    );
    enc.set_codec(None);
    assert!(enc.codec().is_none());

    let mut vec = RtpEncodingParametersVector::new(0);
    vec.push(&enc);
    assert_eq!(vec.len(), 1);
    vec.resize(2);
    let mut enc2 = RtpEncodingParameters::new();
    enc2.set_rid("h");
    assert!(vec.set(1, &enc2));
    assert_eq!(vec.len(), 2);
    let cloned = vec.clone_self();
    assert_eq!(cloned.len(), vec.len());

    let mut init = RtpTransceiverInit::new();
    init.set_direction(RtpTransceiverDirection::SendOnly);
    init.set_send_encodings(&vec);
    init.stream_ids_mut().push(&CxxString::from_str("stream-1"));
    assert_eq!(init.stream_ids().len(), 1);

    let mut offer = PeerConnectionOfferAnswerOptions::new();
    offer.set_offer_to_receive_audio(1);
    offer.set_offer_to_receive_video(1);
    offer.set_voice_activity_detection(true);
    offer.set_ice_restart(false);
    offer.set_use_rtp_mux(true);
    offer.set_raw_packetization_for_video(false);
    offer.set_num_simulcast_layers(0);
    offer.set_use_obsolete_sctp_sdp(false);
    assert_eq!(offer.offer_to_receive_audio(), 1);
    assert_eq!(offer.offer_to_receive_video(), 1);
    assert!(offer.voice_activity_detection());
    assert!(offer.use_rtp_mux());
}

#[test]
fn rtp_encoding_parameters_vector_get_mut() {
    let mut vec = RtpEncodingParametersVector::new(0);
    let mut enc = RtpEncodingParameters::new();
    enc.set_rid("r0");
    vec.push(&enc);

    // 所有型の get_mut で取得したハンドル越しに要素を書き換えられることを確認する。
    // RtpEncodingParameters はフィールドが多いため、set の往復を挟まずに直接書き換える。
    {
        let mut element = vec.get_mut(0).expect("要素が存在する想定");
        element.set_rid("r1");
        element.set_max_bitrate_bps(Some(500_000));
        assert_eq!(element.rid().expect("rid の取得に失敗しました"), "r1");
    }
    // 書き換えがベクタ本体に反映されていることを確認する。
    {
        let element = vec.get(0).expect("要素が存在する想定");
        assert_eq!(element.rid().expect("rid の取得に失敗しました"), "r1");
        assert_eq!(element.max_bitrate_bps(), Some(500_000));
    }

    // 範囲外の index では None を返すことを確認する。
    assert!(vec.get_mut(1).is_none());
}

#[test]
fn rtp_parameters_round_trip() {
    let mut params = RtpParameters::new();
    params.set_transaction_id("tx-1");
    params.set_mid("video-0");
    assert_eq!(
        params
            .transaction_id()
            .expect("transaction_id の取得に失敗しました"),
        "tx-1"
    );
    assert_eq!(params.mid().expect("mid の取得に失敗しました"), "video-0");

    let mut enc = RtpEncodingParameters::new();
    enc.set_rid("r0");
    enc.set_max_bitrate_bps(Some(500_000));
    let mut encodings = RtpEncodingParametersVector::new(0);
    encodings.push(&enc);
    params.set_encodings(&encodings);

    let got = params.encodings();
    assert_eq!(got.len(), 1);
    let first = got.get(0).expect("encodings の取得に失敗しました");
    assert_eq!(first.rid().expect("rid の取得に失敗しました"), "r0");

    params.set_degradation_preference(Some(DegradationPreference::Balanced));
    assert_eq!(
        params.degradation_preference(),
        Some(DegradationPreference::Balanced)
    );
    params.set_degradation_preference(Some(DegradationPreference::MaintainFramerateAndResolution));
    assert_eq!(
        params.degradation_preference(),
        Some(DegradationPreference::MaintainFramerateAndResolution)
    );
    params.set_degradation_preference(None);
    assert_eq!(params.degradation_preference(), None);
}

#[test]
fn rtp_packet_info_fields_roundtrip() {
    let mut info = RtpPacketInfo::new();

    // 生成直後の各フィールドの初期値を確認する。
    assert_eq!(info.ssrc(), 0);
    assert_eq!(info.sequence_number(), 0);
    assert!(info.csrcs().is_empty());
    assert_eq!(info.rtp_timestamp(), 0);
    assert_eq!(info.audio_level(), None);
    assert!(info.absolute_capture_time().is_none());
    assert_eq!(info.local_capture_clock_offset(), None);

    // スカラーのフィールドが setter と getter で往復することを確認する。
    info.set_ssrc(0x1234_5678);
    assert_eq!(info.ssrc(), 0x1234_5678);
    assert_eq!(
        info.as_ref().ssrc(),
        0x1234_5678,
        "借用ハンドルからも設定した SSRC が読める想定でした"
    );
    info.set_sequence_number(0xabcd);
    assert_eq!(info.sequence_number(), 0xabcd);
    assert_eq!(info.as_ref().sequence_number(), 0xabcd);
    info.set_rtp_timestamp(0x0102_0304);
    assert_eq!(info.rtp_timestamp(), 0x0102_0304);
    assert_eq!(info.as_ref().rtp_timestamp(), 0x0102_0304);

    // receive_time はマイクロ秒の値として往復することを確認する。
    info.set_receive_time(1_234_567);
    assert_eq!(info.receive_time(), 1_234_567);
    assert_eq!(info.as_ref().receive_time(), 1_234_567);

    // CSRC の一覧が設定した内容と一致することを確認する。
    info.set_csrcs(&[1, 2, 3]);
    assert_eq!(info.csrcs(), vec![1, 2, 3]);
    assert_eq!(info.as_ref().csrcs(), vec![1, 2, 3]);
    // 空の一覧に置き換えた場合も反映されることを確認する。
    info.set_csrcs(&[]);
    assert!(info.csrcs().is_empty());

    // optional のフィールドが値を設定した状態と未設定の状態の両方で往復することを
    // 確認する。
    info.set_audio_level(Some(42));
    assert_eq!(info.audio_level(), Some(42));
    assert_eq!(info.as_ref().audio_level(), Some(42));
    info.set_audio_level(None);
    assert_eq!(info.audio_level(), None);
    assert_eq!(info.as_ref().audio_level(), None);

    info.set_local_capture_clock_offset(Some(-5_000));
    assert_eq!(info.local_capture_clock_offset(), Some(-5_000));
    assert_eq!(info.as_ref().local_capture_clock_offset(), Some(-5_000));
    info.set_local_capture_clock_offset(None);
    assert_eq!(info.local_capture_clock_offset(), None);
    assert_eq!(info.as_ref().local_capture_clock_offset(), None);

    // absolute capture time も設定した値がコピーされて往復することを確認する。
    let mut capture_time = AbsoluteCaptureTime::new();
    capture_time.set_absolute_capture_timestamp(0x0000_0001_8000_0000);
    capture_time.set_estimated_capture_clock_offset(Some(700_000));
    info.set_absolute_capture_time(Some(&capture_time));
    let got = info
        .absolute_capture_time()
        .expect("absolute capture time が設定されている想定でした");
    assert_eq!(
        got.absolute_capture_timestamp(),
        0x0000_0001_8000_0000,
        "設定した absolute capture timestamp が読める想定でした"
    );
    assert_eq!(got.estimated_capture_clock_offset(), Some(700_000));
    let got = info
        .as_ref()
        .absolute_capture_time()
        .expect("借用ハンドルからも absolute capture time が読める想定でした");
    assert_eq!(got.absolute_capture_timestamp(), 0x0000_0001_8000_0000);
    assert_eq!(got.estimated_capture_clock_offset(), Some(700_000));
    info.set_absolute_capture_time(None);
    assert!(info.absolute_capture_time().is_none());
    assert!(info.as_ref().absolute_capture_time().is_none());
}

#[test]
fn rtp_packet_infos_entries() {
    // 要素が無い場合は空として扱われることを確認する。
    let empty = RtpPacketInfos::new(Vec::new());
    assert_eq!(empty.len(), 0);
    assert!(empty.is_empty());
    assert!(empty.get(0).is_none());
    assert!(empty.as_ref().get(0).is_none());

    let mut first = RtpPacketInfo::new();
    first.set_ssrc(111);
    first.set_sequence_number(1);
    first.set_rtp_timestamp(1_000);
    first.set_receive_time(2_000_000);
    first.set_csrcs(&[7, 8]);
    first.set_audio_level(Some(9));

    let mut second = RtpPacketInfo::new();
    second.set_ssrc(222);
    second.set_sequence_number(2);
    second.set_rtp_timestamp(2_000);
    second.set_receive_time(3_000_000);
    second.set_local_capture_clock_offset(Some(-1_000));

    // 生成に渡した RtpPacketInfo はここで破棄される。RtpPacketInfos が内容を
    // コピーして保持しているため、以降も同じ値が読めることを確認する。
    let infos = RtpPacketInfos::new(vec![first, second]);
    assert_eq!(infos.len(), 2);
    assert!(!infos.is_empty());

    let entry = infos
        .get(0)
        .expect("0 番目のパケット情報が取得できる想定でした");
    assert_eq!(entry.ssrc(), 111);
    assert_eq!(entry.sequence_number(), 1);
    assert_eq!(entry.rtp_timestamp(), 1_000);
    assert_eq!(entry.receive_time(), 2_000_000);
    assert_eq!(entry.csrcs(), vec![7, 8]);
    assert_eq!(entry.audio_level(), Some(9));

    let entry = infos
        .get(1)
        .expect("1 番目のパケット情報が取得できる想定でした");
    assert_eq!(entry.ssrc(), 222);
    assert_eq!(entry.sequence_number(), 2);
    assert_eq!(entry.rtp_timestamp(), 2_000);
    assert_eq!(entry.receive_time(), 3_000_000);
    assert!(entry.csrcs().is_empty());
    assert_eq!(entry.audio_level(), None);
    assert_eq!(entry.local_capture_clock_offset(), Some(-1_000));

    // 範囲外の index では要素を返さないことを確認する。
    assert!(infos.get(2).is_none());

    // 借用ハンドル経由でも同じ件数と要素が取得できることを確認する。
    let infos_ref = infos.as_ref();
    assert_eq!(infos_ref.len(), 2);
    assert!(!infos_ref.is_empty());
    assert_eq!(
        infos_ref
            .get(1)
            .expect("借用ハンドルから 1 番目のパケット情報が取得できる想定でした")
            .ssrc(),
        222
    );
    assert!(infos_ref.get(2).is_none());
}

#[test]
fn audio_track_sink_receives_packet_infos_and_timestamp() {
    /// ハンドラが受け取った値。
    struct ObservedAudio {
        /// 受け取った absolute capture timestamp (ミリ秒)。
        absolute_capture_timestamp_ms: Option<i64>,
        /// 受け取った RtpPacketInfos の個数。
        packet_infos_len: usize,
        /// 受け取った RtpPacketInfos が空だったかどうか。
        packet_infos_empty: bool,
        /// 受け取った先頭の RtpPacketInfo の SSRC。
        first_ssrc: Option<u32>,
        /// 受け取った先頭の RtpPacketInfo のシーケンス番号。
        first_sequence_number: Option<u16>,
    }

    /// 受け取った値を記録するハンドラ。
    struct RecordingAudioTrackSinkHandler {
        /// 受け取った値をテストへ送るチャネル。
        tx: mpsc::Sender<ObservedAudio>,
    }

    impl AudioTrackSinkHandler for RecordingAudioTrackSinkHandler {
        fn on_data(
            &mut self,
            _audio_data: &[u8],
            _bits_per_sample: i32,
            _sample_rate: i32,
            _number_of_channels: usize,
            _number_of_frames: usize,
            absolute_capture_timestamp_ms: Option<i64>,
            packet_infos: RtpPacketInfosRef<'_>,
        ) {
            let first = packet_infos.get(0);
            self.tx
                .send(ObservedAudio {
                    absolute_capture_timestamp_ms,
                    packet_infos_len: packet_infos.len(),
                    packet_infos_empty: packet_infos.is_empty(),
                    first_ssrc: first.map(|info| info.ssrc()),
                    first_sequence_number: first.map(|info| info.sequence_number()),
                })
                .expect("観測結果の送信に失敗しました");
        }
    }

    let (tx, rx) = mpsc::channel();
    let sink = AudioTrackSink::new_with_handler(Box::new(RecordingAudioTrackSinkHandler { tx }));
    let sink_ptr = AudioTrackSinkPtr::from_raw(
        NonNull::new(sink.as_ptr()).expect("AudioTrackSink のポインタが null でした"),
    );

    let mut info = RtpPacketInfo::new();
    info.set_ssrc(0x1234_5678);
    info.set_sequence_number(0x0042);
    let infos = RtpPacketInfos::new(vec![info]);
    let empty_infos = RtpPacketInfos::new(Vec::new());
    let audio_data = vec![0u8; 960];

    // タイムスタンプと RtpPacketInfos を指定して送出する。
    // Safety: sink はこのスコープの間ずっと生きている。
    unsafe {
        sink_ptr.on_data(
            &audio_data,
            16,
            48_000,
            1,
            480,
            Some(1_700_000_000_000),
            infos.as_ref(),
        );
    }
    // 空の RtpPacketInfos を指定して送出する。
    // Safety: sink はこのスコープの間ずっと生きている。
    unsafe {
        sink_ptr.on_data(
            &audio_data,
            16,
            48_000,
            1,
            480,
            Some(1_700_000_000_001),
            empty_infos.as_ref(),
        );
    }
    // タイムスタンプを指定せずに送出する。
    // Safety: sink はこのスコープの間ずっと生きている。
    unsafe {
        sink_ptr.on_data(&audio_data, 16, 48_000, 1, 480, None, empty_infos.as_ref());
    }

    let observed: Vec<ObservedAudio> = rx.try_iter().collect();
    assert_eq!(
        observed.len(),
        3,
        "送出した回数だけハンドラが呼ばれる想定でした"
    );

    // タイムスタンプと RtpPacketInfos を指定した場合に同じ値が観測されることを確認する。
    assert_eq!(
        observed[0].absolute_capture_timestamp_ms,
        Some(1_700_000_000_000),
        "指定したタイムスタンプがそのまま観測される想定でした"
    );
    assert_eq!(
        observed[0].packet_infos_len, 1,
        "指定した RtpPacketInfos の個数が観測される想定でした"
    );
    assert!(
        !observed[0].packet_infos_empty,
        "要素のある RtpPacketInfos が空として観測されました"
    );
    assert_eq!(
        observed[0].first_ssrc,
        Some(0x1234_5678),
        "指定した SSRC がそのまま観測される想定でした"
    );
    assert_eq!(
        observed[0].first_sequence_number,
        Some(0x0042),
        "指定したシーケンス番号がそのまま観測される想定でした"
    );

    // 空の RtpPacketInfos を指定した場合に空として観測されることを確認する。
    assert_eq!(
        observed[1].packet_infos_len, 0,
        "空の RtpPacketInfos の個数が 0 として観測される想定でした"
    );
    assert!(
        observed[1].packet_infos_empty,
        "空の RtpPacketInfos が空として観測されませんでした"
    );
    assert_eq!(
        observed[1].first_ssrc, None,
        "空の RtpPacketInfos から要素が取得できない想定でした"
    );

    // タイムスタンプを指定しない場合に None として観測されることを確認する。
    assert_eq!(
        observed[2].absolute_capture_timestamp_ms, None,
        "タイムスタンプを指定しない場合に None として観測される想定でした"
    );
}

#[test]
fn absolute_capture_time_roundtrip() {
    let mut capture_time = AbsoluteCaptureTime::new();

    // 初期値を確認する。
    assert_eq!(capture_time.absolute_capture_timestamp(), 0);
    assert_eq!(capture_time.estimated_capture_clock_offset(), None);

    // 2 つのフィールドが setter と getter で往復することを確認する。
    capture_time.set_absolute_capture_timestamp(0x0000_0002_1234_5678);
    assert_eq!(
        capture_time.absolute_capture_timestamp(),
        0x0000_0002_1234_5678
    );
    capture_time.set_estimated_capture_clock_offset(Some(-123_456));
    assert_eq!(
        capture_time.estimated_capture_clock_offset(),
        Some(-123_456)
    );

    // 未設定に戻せることを確認する。
    capture_time.set_estimated_capture_clock_offset(None);
    assert_eq!(capture_time.estimated_capture_clock_offset(), None);
}

#[test]
fn rtp_sender_get_set_parameters() {
    let dec_audio = AudioDecoderFactory::builtin();
    let enc_audio = AudioEncoderFactory::builtin();
    let enc_video = VideoEncoderFactory::builtin();
    let dec_video = VideoDecoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();

    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps_factory = create_deps(&network, &signaling, &env);
    deps_factory.set_audio_encoder_factory(&enc_audio);
    deps_factory.set_audio_decoder_factory(&dec_audio);
    deps_factory.set_video_encoder_factory(enc_video);
    deps_factory.set_video_decoder_factory(dec_video);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps_factory)
        .expect("PeerConnectionFactory の生成に失敗しました");

    let source = AdaptedVideoTrackSource::new();
    let vts = source.cast_to_video_track_source();
    let track = factory
        .create_video_track(&vts, "video-track-1")
        .expect("VideoTrack の生成に失敗しました");

    let pc_config = PeerConnectionRtcConfiguration::new();
    let observer = PeerConnectionObserver::new_with_handler(Box::new(NoopHandler));
    let pc_deps = PeerConnectionDependencies::new(&observer);
    let pc = PeerConnection::create(&factory, &pc_config, pc_deps)
        .expect("PeerConnection の生成に失敗しました");

    let stream_track = track.cast_to_media_stream_track();
    let mut stream_ids = StringVector::new(0);
    stream_ids.push(&CxxString::from_str("stream-0"));
    let mut sender = pc
        .add_track(&stream_track, &stream_ids)
        .expect("AddTrack が失敗しました");

    let params = sender.get_parameters();
    sender
        .set_parameters(&params)
        .expect("set_parameters が失敗しました");
}

#[test]
fn rtp_and_peer_connection_refcounted_wrappers_clone() {
    // Windows では libwebrtc の WinsockInitializer で Winsock を初期化する。
    let _winsock = initialize_winsock();

    // Factory と ConnectionContext を組み立てる。
    let dec_audio = AudioDecoderFactory::builtin();
    let enc_audio = AudioEncoderFactory::builtin();
    let enc_video = VideoEncoderFactory::builtin();
    let dec_video = VideoDecoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps_factory = create_deps(&network, &signaling, &env);
    deps_factory.set_audio_encoder_factory(&enc_audio);
    deps_factory.set_audio_decoder_factory(&dec_audio);
    deps_factory.set_video_encoder_factory(enc_video);
    deps_factory.set_video_decoder_factory(dec_video);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let (factory, context) = PeerConnectionFactory::create_modular_with_context(deps_factory)
        .expect("PeerConnectionFactory の生成に失敗しました");

    // PeerConnectionFactory の clone。
    let factory_clone = factory.clone();
    assert_eq!(
        factory.as_ptr(),
        factory_clone.as_ptr(),
        "PeerConnectionFactory の clone が別の実体を指しています"
    );

    // ConnectionContext の clone。
    let context_clone = context.clone();
    assert_eq!(
        context.as_ptr(),
        context_clone.as_ptr(),
        "ConnectionContext の clone が別の実体を指しています"
    );
    drop(context);
    assert!(
        !context_clone.default_network_manager().as_ptr().is_null(),
        "元の ConnectionContext の drop 後に clone が使えません"
    );
    assert!(
        !context_clone.default_socket_factory().as_ptr().is_null(),
        "元の ConnectionContext の drop 後に clone が使えません"
    );

    // PeerConnection の clone。
    let pc_config = PeerConnectionRtcConfiguration::new();
    let observer = PeerConnectionObserver::new_with_handler(Box::new(NoopHandler));
    let pc_deps = PeerConnectionDependencies::new(&observer);
    let pc = PeerConnection::create(&factory, &pc_config, pc_deps)
        .expect("PeerConnection の生成に失敗しました");
    let pc_clone = pc.clone();
    assert_eq!(
        pc.as_ptr(),
        pc_clone.as_ptr(),
        "PeerConnection の clone が別の実体を指しています"
    );
    drop(pc);

    // MediaStreamTrack の clone。
    let source = AdaptedVideoTrackSource::new();
    let vts = source.cast_to_video_track_source();
    let send_track = factory
        .create_video_track(&vts, "video-track-clone-send")
        .expect("VideoTrack の生成に失敗しました");
    let recv_track = factory
        .create_video_track(&vts, "video-track-clone-recv")
        .expect("VideoTrack の生成に失敗しました");
    let stream_track = send_track.cast_to_media_stream_track();
    let stream_track_clone = stream_track.clone();
    assert_eq!(
        stream_track.as_refcounted_ptr(),
        stream_track_clone.as_refcounted_ptr(),
        "MediaStreamTrack の clone が別の実体を指しています"
    );
    // clone 経由の操作が元のハンドルから見えることを確認する。
    assert!(
        stream_track_clone.set_enabled(false),
        "clone した MediaStreamTrack の set_enabled が失敗しました"
    );
    assert!(
        !stream_track.enabled(),
        "clone 経由の set_enabled が元の MediaStreamTrack に反映されていません"
    );
    drop(stream_track);
    assert!(
        !stream_track_clone.enabled(),
        "元の MediaStreamTrack の drop 後に clone が使えません"
    );

    // 元の PeerConnectionFactory を drop しても、clone で media stream を生成できることを確認する。
    drop(factory);
    let stream = factory_clone
        .create_local_media_stream("stream-clone")
        .expect("CreateLocalMediaStream が失敗しました");
    assert_eq!(
        stream.id().expect("MediaStream の id 取得に失敗しました"),
        "stream-clone",
        "元の PeerConnectionFactory の drop 後に clone が使えません"
    );

    // RtpSender の clone。
    let mut stream_ids = StringVector::new(0);
    stream_ids.push(&CxxString::from_str("stream-clone"));
    let sender = pc_clone
        .add_track(&stream_track_clone, &stream_ids)
        .expect("AddTrack が失敗しました");
    let sender_clone = sender.clone();
    assert_eq!(
        sender.as_refcounted_ptr(),
        sender_clone.as_refcounted_ptr(),
        "RtpSender の clone が別の実体を指しています"
    );
    drop(sender);
    let _ = sender_clone.get_parameters();

    // RtpTransceiver と RtpReceiver の clone。
    let mut transceiver_init = RtpTransceiverInit::new();
    transceiver_init.set_direction(RtpTransceiverDirection::SendRecv);
    let transceiver = pc_clone
        .add_transceiver_with_track(&recv_track, &transceiver_init)
        .expect("AddTransceiverWithTrack が失敗しました");
    let transceiver_clone = transceiver.clone();
    assert_eq!(
        transceiver.as_ptr(),
        transceiver_clone.as_ptr(),
        "RtpTransceiver の clone が別の実体を指しています"
    );
    let receiver = transceiver.receiver();
    let receiver_clone = receiver.clone();
    // RtpReceiver は実体のポインタを取り出す公開 API を持たないため、
    // 同じ実体を指していることを受信トラックの id の一致で確認する。
    let track_id = receiver
        .track()
        .id()
        .expect("受信トラックの id 取得に失敗しました");
    assert_eq!(
        receiver_clone
            .track()
            .id()
            .expect("受信トラックの id 取得に失敗しました"),
        track_id,
        "RtpReceiver の clone が別の実体を指しています"
    );
    drop(receiver);
    assert_eq!(
        receiver_clone
            .track()
            .id()
            .expect("受信トラックの id 取得に失敗しました"),
        track_id,
        "元の RtpReceiver の drop 後に clone が使えません"
    );
    drop(transceiver);
    let _ = transceiver_clone.receiver();

    // DataChannel の clone。
    let data_channel_init = DataChannelInit::new();
    let data_channel = pc_clone
        .create_data_channel("dc-clone", &data_channel_init)
        .expect("DataChannel の生成に失敗しました");
    let data_channel_clone = data_channel.clone();
    assert_eq!(
        data_channel.as_ptr(),
        data_channel_clone.as_ptr(),
        "DataChannel の clone が別の実体を指しています"
    );
    drop(data_channel);
    assert_eq!(
        data_channel_clone
            .label()
            .expect("DataChannel のラベル取得に失敗しました"),
        "dc-clone",
        "元の DataChannel の drop 後に clone が使えません"
    );

    // DtlsTransport の clone。offer を設定して transport を生成してから mid で取得する。
    let sdp = create_offer(&pc_clone);
    set_local_description(&pc_clone, SdpType::Offer, &sdp);
    let dtls_transport = pc_clone
        .lookup_dtls_transport_by_mid("0")
        .expect("DtlsTransport の取得に失敗しました");
    let dtls_state = dtls_transport.state();
    let dtls_transport_clone = dtls_transport.clone();
    assert_eq!(
        dtls_transport_clone.state(),
        dtls_state,
        "DtlsTransport の clone が別の実体を指しています"
    );
    drop(dtls_transport);
    assert_eq!(
        dtls_transport_clone.state(),
        dtls_state,
        "元の DtlsTransport の drop 後に clone が使えません"
    );
    // DtlsTransport の observer の登録と解除は、transport を生成したネットワークスレッドで行う。
    network.blocking_call({
        let dtls_transport = dtls_transport_clone.clone();
        move || {
            let dtls_observer = DtlsTransportObserver::new_with_handler(Box::new(NoopHandler));
            dtls_transport.register_observer(&dtls_observer);
            dtls_transport.unregister_observer();
        }
    });
}

#[test]
fn peer_connection_create_and_transceiver() {
    // Factory を組み立てる。
    let dec = AudioDecoderFactory::builtin();
    let enc = AudioEncoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps_factory = create_deps(&network, &signaling, &env);
    deps_factory.set_audio_encoder_factory(&enc);
    deps_factory.set_audio_decoder_factory(&dec);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps_factory)
        .expect("PeerConnectionFactory の生成に失敗しました");

    // PC 用の構成と observer/dependencies を準備する。
    let pc_config = PeerConnectionRtcConfiguration::new();
    let observer = PeerConnectionObserver::new_with_handler(Box::new(NoopHandler));
    let pc_deps = PeerConnectionDependencies::new(&observer);

    // PeerConnection を生成し、取得できることを確認する。
    let pc = PeerConnection::create(&factory, &pc_config, pc_deps)
        .expect("PeerConnection の生成に失敗しました");
    assert!(!pc.as_ptr().is_null());
}

#[test]
fn rtp_receiver_stream_ids() {
    // Windows では libwebrtc の WinsockInitializer で Winsock を初期化する。
    let _winsock = initialize_winsock();

    // 受信側の on_track で渡される送受信器から、送信側が付けた Stream ID 群が返ることを確認する。
    struct TrackHandler {
        tx: mpsc::Sender<Vec<String>>,
    }

    impl PeerConnectionObserverHandler for TrackHandler {
        fn on_track(&mut self, transceiver: RtpTransceiver) {
            let ids = transceiver.receiver().stream_ids();
            let mut out = Vec::new();
            for i in 0..ids.len() {
                out.push(ids.get(i).expect("Stream ID の取得に失敗しました"));
            }
            let _ = self.tx.send(out);
        }
    }

    // Factory を組み立てる。
    let dec_audio = AudioDecoderFactory::builtin();
    let enc_audio = AudioEncoderFactory::builtin();
    let enc_video = VideoEncoderFactory::builtin();
    let dec_video = VideoDecoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps_factory = create_deps(&network, &signaling, &env);
    deps_factory.set_audio_encoder_factory(&enc_audio);
    deps_factory.set_audio_decoder_factory(&dec_audio);
    deps_factory.set_video_encoder_factory(enc_video);
    deps_factory.set_video_decoder_factory(dec_video);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps_factory)
        .expect("PeerConnectionFactory の生成に失敗しました");

    // 送信側の PeerConnection を生成し、映像トラックを 2 件追加する。
    // 1 件目には Stream ID を 1 件付け、2 件目には付けず、空の場合の振る舞いも確認する。
    let pc_config = PeerConnectionRtcConfiguration::new();
    let offer_observer = PeerConnectionObserver::new_with_handler(Box::new(NoopHandler));
    let offer_deps = PeerConnectionDependencies::new(&offer_observer);
    let offer_pc = PeerConnection::create(&factory, &pc_config, offer_deps)
        .expect("PeerConnection の生成に失敗しました");
    let source = AdaptedVideoTrackSource::new();
    let vts = source.cast_to_video_track_source();
    let track = factory
        .create_video_track(&vts, "video-track-1")
        .expect("VideoTrack の生成に失敗しました");
    let stream_track = track.cast_to_media_stream_track();
    let mut offer_stream_ids = StringVector::new(0);
    offer_stream_ids.push(&CxxString::from_str("loopback-stream"));
    offer_pc
        .add_track(&stream_track, &offer_stream_ids)
        .expect("AddTrack が失敗しました");
    let empty_track = factory
        .create_video_track(&vts, "video-track-2")
        .expect("VideoTrack の生成に失敗しました");
    let empty_stream_track = empty_track.cast_to_media_stream_track();
    let empty_stream_ids = StringVector::new(0);
    offer_pc
        .add_track(&empty_stream_track, &empty_stream_ids)
        .expect("AddTrack が失敗しました");

    // 受信側の PeerConnection を生成する。on_track 到達時の Stream ID 群を受け取る。
    let (track_tx, track_rx) = mpsc::channel::<Vec<String>>();
    let answer_observer =
        PeerConnectionObserver::new_with_handler(Box::new(TrackHandler { tx: track_tx }));
    let answer_deps = PeerConnectionDependencies::new(&answer_observer);
    let answer_pc = PeerConnection::create(&factory, &pc_config, answer_deps)
        .expect("PeerConnection の生成に失敗しました");

    // 送信側で Offer を生成して設定する。
    let sdp = create_offer(&offer_pc);
    set_local_description(&offer_pc, SdpType::Offer, &sdp);

    // 受信側に Offer を設定し、on_track で届く 2 件の Stream ID 群を確認する。
    // 到達順は問わないため、両方受け取ってから並べ替えて比較する。
    set_remote_description(&answer_pc, SdpType::Offer, &sdp);
    let mut received = Vec::new();
    for _ in 0..2 {
        received.push(
            track_rx
                .recv_timeout(Duration::from_secs(10))
                .expect("on_track がタイムアウトしました"),
        );
    }
    received.sort();
    assert_eq!(
        received,
        vec![Vec::<String>::new(), vec!["loopback-stream".to_string()]]
    );
}

#[test]
fn signaling_state_from_raw_and_to_raw() {
    // C 側の定数と Rust 側の値が双方向に対応していることを確認する。
    let cases = [
        (
            unsafe { ffi::webrtc_PeerConnectionInterface_SignalingState_kStable },
            SignalingState::Stable,
        ),
        (
            unsafe { ffi::webrtc_PeerConnectionInterface_SignalingState_kHaveLocalOffer },
            SignalingState::HaveLocalOffer,
        ),
        (
            unsafe { ffi::webrtc_PeerConnectionInterface_SignalingState_kHaveRemoteOffer },
            SignalingState::HaveRemoteOffer,
        ),
        (
            unsafe { ffi::webrtc_PeerConnectionInterface_SignalingState_kHaveLocalPranswer },
            SignalingState::HaveLocalPranswer,
        ),
        (
            unsafe { ffi::webrtc_PeerConnectionInterface_SignalingState_kHaveRemotePranswer },
            SignalingState::HaveRemotePranswer,
        ),
        (
            unsafe { ffi::webrtc_PeerConnectionInterface_SignalingState_kClosed },
            SignalingState::Closed,
        ),
    ];
    for (value, expected) in cases {
        assert_eq!(
            SignalingState::from_raw(value),
            expected,
            "SignalingState の from_raw が定数に対応していません"
        );
        assert_eq!(
            expected.to_raw(),
            value,
            "SignalingState の to_raw が定数に対応していません"
        );
    }

    // 未知の値は Unknown として保持され、そのまま戻る。
    assert_eq!(SignalingState::from_raw(999), SignalingState::Unknown(999));
    assert_eq!(SignalingState::Unknown(999).to_raw(), 999);
}

#[test]
fn signaling_state_change_is_observed() {
    // Windows では libwebrtc の WinsockInitializer で Winsock を初期化する。
    let _winsock = initialize_winsock();

    // SignalingState の変化が observer へ届くことを確認する。
    struct SignalingHandler {
        tx: mpsc::Sender<SignalingState>,
    }

    impl PeerConnectionObserverHandler for SignalingHandler {
        fn on_signaling_change(&mut self, new_state: SignalingState) {
            let _ = self.tx.send(new_state);
        }
    }

    // Factory を組み立てる。
    let dec_audio = AudioDecoderFactory::builtin();
    let enc_audio = AudioEncoderFactory::builtin();
    let enc_video = VideoEncoderFactory::builtin();
    let dec_video = VideoDecoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps_factory = create_deps(&network, &signaling, &env);
    deps_factory.set_audio_encoder_factory(&enc_audio);
    deps_factory.set_audio_decoder_factory(&dec_audio);
    deps_factory.set_video_encoder_factory(enc_video);
    deps_factory.set_video_decoder_factory(dec_video);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps_factory)
        .expect("PeerConnectionFactory の生成に失敗しました");

    // 送信側と受信側の PeerConnection を生成する。
    let pc_config = PeerConnectionRtcConfiguration::new();
    let (offer_tx, offer_rx) = mpsc::channel::<SignalingState>();
    let offer_observer =
        PeerConnectionObserver::new_with_handler(Box::new(SignalingHandler { tx: offer_tx }));
    let offer_deps = PeerConnectionDependencies::new(&offer_observer);
    let offer_pc = PeerConnection::create(&factory, &pc_config, offer_deps)
        .expect("PeerConnection の生成に失敗しました");
    let (answer_tx, answer_rx) = mpsc::channel::<SignalingState>();
    let answer_observer =
        PeerConnectionObserver::new_with_handler(Box::new(SignalingHandler { tx: answer_tx }));
    let answer_deps = PeerConnectionDependencies::new(&answer_observer);
    let answer_pc = PeerConnection::create(&factory, &pc_config, answer_deps)
        .expect("PeerConnection の生成に失敗しました");

    // 送信側で Offer を生成して設定し、HaveLocalOffer になることを確認する。
    let sdp = create_offer(&offer_pc);
    set_local_description(&offer_pc, SdpType::Offer, &sdp);
    assert_eq!(
        offer_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("on_signaling_change (HaveLocalOffer) がタイムアウトしました"),
        SignalingState::HaveLocalOffer,
        "setLocalDescription(offer) 後の SignalingState が HaveLocalOffer ではありません"
    );

    // 受信側に Offer を設定し、HaveRemoteOffer になることを確認する。
    set_remote_description(&answer_pc, SdpType::Offer, &sdp);
    assert_eq!(
        answer_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("on_signaling_change (HaveRemoteOffer) がタイムアウトしました"),
        SignalingState::HaveRemoteOffer,
        "setRemoteDescription(offer) 後の SignalingState が HaveRemoteOffer ではありません"
    );

    // 受信側で Answer を生成して設定し、Stable に戻ることを確認する。
    let answer_sdp = create_answer(&answer_pc);
    set_local_description(&answer_pc, SdpType::Answer, &answer_sdp);
    assert_eq!(
        answer_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("on_signaling_change (Stable) がタイムアウトしました"),
        SignalingState::Stable,
        "setLocalDescription(answer) 後の SignalingState が Stable ではありません"
    );
}

#[test]
fn media_stream_track_state() {
    // 整数と列挙の対応を確認する。C 側の定数との対応が崩れていないことも見る。
    assert_eq!(
        MediaStreamTrackState::from_raw(unsafe {
            ffi::webrtc_MediaStreamTrackInterface_TrackState_kLive
        }),
        MediaStreamTrackState::Live
    );
    assert_eq!(
        MediaStreamTrackState::from_raw(unsafe {
            ffi::webrtc_MediaStreamTrackInterface_TrackState_kEnded
        }),
        MediaStreamTrackState::Ended
    );
    assert_eq!(
        MediaStreamTrackState::from_raw(999),
        MediaStreamTrackState::Unknown(999)
    );
    assert_eq!(MediaStreamTrackState::Unknown(999).to_raw(), 999);

    // Factory を組み立てる。
    let dec_audio = AudioDecoderFactory::builtin();
    let enc_audio = AudioEncoderFactory::builtin();
    let enc_video = VideoEncoderFactory::builtin();
    let dec_video = VideoDecoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps_factory = create_deps(&network, &signaling, &env);
    deps_factory.set_audio_encoder_factory(&enc_audio);
    deps_factory.set_audio_decoder_factory(&dec_audio);
    deps_factory.set_video_encoder_factory(enc_video);
    deps_factory.set_video_decoder_factory(dec_video);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps_factory)
        .expect("PeerConnectionFactory の生成に失敗しました");

    // 生成直後の映像トラックが生きた状態であることを確認する。
    let source = AdaptedVideoTrackSource::new();
    let vts = source.cast_to_video_track_source();
    let track = factory
        .create_video_track(&vts, "video-track-state")
        .expect("VideoTrack の生成に失敗しました");
    let stream_track = track.cast_to_media_stream_track();
    assert_eq!(stream_track.state(), MediaStreamTrackState::Live);
}

#[test]
fn peer_connection_lookup_dtls_transport() {
    // Windows では libwebrtc の WinsockInitializer で Winsock を初期化する。
    let _winsock = initialize_winsock();

    let dec = AudioDecoderFactory::builtin();
    let enc = AudioEncoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps_factory = create_deps(&network, &signaling, &env);
    deps_factory.set_audio_encoder_factory(&enc);
    deps_factory.set_audio_decoder_factory(&dec);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps_factory)
        .expect("PeerConnectionFactory の生成に失敗しました");

    let pc_config = PeerConnectionRtcConfiguration::new();
    let observer = PeerConnectionObserver::new_with_handler(Box::new(NoopHandler));
    let pc_deps = PeerConnectionDependencies::new(&observer);
    let pc = PeerConnection::create(&factory, &pc_config, pc_deps)
        .expect("PeerConnection の生成に失敗しました");

    let mut transceiver_init = RtpTransceiverInit::new();
    transceiver_init.set_direction(RtpTransceiverDirection::SendRecv);
    let _ = pc
        .add_transceiver(MediaType::Audio, &transceiver_init)
        .expect("transceiver の追加に失敗しました");

    // local description を設定しないと transport が生成されないため、offer を設定する。
    let sdp = create_offer(&pc);
    set_local_description(&pc, SdpType::Offer, &sdp);

    let dtls_transport = pc
        .lookup_dtls_transport_by_mid("0")
        .expect("DtlsTransport の取得に失敗しました");
    let _ = dtls_transport.state();
    // DtlsTransport の observer の登録と解除は、transport を生成したネットワークスレッドで行う。
    network.blocking_call(move || {
        let observer = DtlsTransportObserver::new_with_handler(Box::new(NoopHandler));
        dtls_transport.register_observer(&observer);
        dtls_transport.unregister_observer();
    });
}

#[test]
fn get_stats_delivers_report() {
    let dec = AudioDecoderFactory::builtin();
    let enc = AudioEncoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps_factory = create_deps(&network, &signaling, &env);
    deps_factory.set_audio_encoder_factory(&enc);
    deps_factory.set_audio_decoder_factory(&dec);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps_factory)
        .expect("PeerConnectionFactory の生成に失敗しました");

    let pc_config = PeerConnectionRtcConfiguration::new();
    let observer = PeerConnectionObserver::new_with_handler(Box::new(NoopHandler));
    let pc_deps = PeerConnectionDependencies::new(&observer);
    let pc = PeerConnection::create(&factory, &pc_config, pc_deps)
        .expect("PeerConnection の生成に失敗しました");

    let (tx, rx) = mpsc::channel::<()>();
    pc.get_stats(move |_report| {
        let _ = tx.send(());
    });

    // 配信はシグナリングスレッドで非同期に行われるため、コールバック発火を待つ。
    rx.recv_timeout(Duration::from_secs(10))
        .expect("get_stats のコールバックが呼ばれませんでした");
}

#[test]
fn peer_connection_create_with_proxy_allocator() {
    let dec = AudioDecoderFactory::builtin();
    let enc = AudioEncoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps_factory = create_deps(&network, &signaling, &env);
    deps_factory.set_audio_encoder_factory(&enc);
    deps_factory.set_audio_decoder_factory(&dec);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let (factory, context) = PeerConnectionFactory::create_modular_with_context(deps_factory)
        .expect("PeerConnectionFactory と ConnectionContext の生成に失敗しました");

    let network_manager = context.default_network_manager();
    let socket_factory = context.default_socket_factory();
    assert!(!network_manager.as_ptr().is_null());
    assert!(!socket_factory.as_ptr().is_null());

    let pc_config = PeerConnectionRtcConfiguration::new();
    let observer = PeerConnectionObserver::new_with_handler(Box::new(NoopHandler));
    let mut pc_deps = PeerConnectionDependencies::new(&observer);
    pc_deps.set_proxy(
        network_manager,
        socket_factory,
        "127.0.0.1",
        8080,
        "user",
        "pass",
        "shiguredo_webrtc test",
    );
    let pc = PeerConnection::create(&factory, &pc_config, pc_deps)
        .expect("Proxy 設定付き PeerConnection の生成に失敗しました");
    assert!(!pc.as_ptr().is_null());
}

#[test]
fn video_track_and_transceiver_with_track() {
    let dec_audio = AudioDecoderFactory::builtin();
    let enc_audio = AudioEncoderFactory::builtin();
    let enc_video = VideoEncoderFactory::builtin();
    let dec_video = VideoDecoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();

    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps_factory = create_deps(&network, &signaling, &env);
    deps_factory.set_audio_encoder_factory(&enc_audio);
    deps_factory.set_audio_decoder_factory(&dec_audio);
    deps_factory.set_video_encoder_factory(enc_video);
    deps_factory.set_video_decoder_factory(dec_video);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps_factory)
        .expect("PeerConnectionFactory の生成に失敗しました");

    // VideoTrack を生成する。
    let source = AdaptedVideoTrackSource::new();
    let vts = source.cast_to_video_track_source();
    let track = factory
        .create_video_track(&vts, "video-track-0")
        .expect("VideoTrack の生成に失敗しました");
    // ついでにフレーム投入 API も呼んでおく。
    let buf = I420Buffer::new(2, 2);
    let frame_buffer = buf.cast_to_video_frame_buffer();
    let frame = VideoFrame::builder(&frame_buffer)
        .set_timestamp_us(1_000_000)
        .set_timestamp_rtp(0)
        .build();
    source.on_frame(&frame);

    // PeerConnection を作成し、トラック付きで transceiver を追加する。
    let pc_config = PeerConnectionRtcConfiguration::new();
    let observer = PeerConnectionObserver::new_with_handler(Box::new(NoopHandler));
    let pc_deps = PeerConnectionDependencies::new(&observer);
    let pc = PeerConnection::create(&factory, &pc_config, pc_deps)
        .expect("PeerConnection の生成に失敗しました");

    let mut init = RtpTransceiverInit::new();
    init.set_direction(RtpTransceiverDirection::SendOnly);
    pc.add_transceiver_with_track(&track, &init)
        .expect("AddTransceiverWithTrack が失敗しました");
}

#[test]
fn peer_connection_observer_and_dependencies() {
    let observer = PeerConnectionObserver::new_with_handler(Box::new(NoopHandler));
    let deps = PeerConnectionDependencies::new(&observer);
    assert!(!deps.as_ptr().is_null());
}

#[test]
fn peer_connection_dependencies_set_tls_cert_verifier() {
    struct TestVerifier {
        dropped: Arc<AtomicBool>,
    }

    impl SSLCertificateVerifierHandler for TestVerifier {
        fn verify_chain(&mut self, _chain: SSLCertChainRef<'_>) -> bool {
            true
        }
    }

    impl Drop for TestVerifier {
        fn drop(&mut self) {
            self.dropped.store(true, Ordering::SeqCst);
        }
    }

    let dropped = Arc::new(AtomicBool::new(false));
    let observer = PeerConnectionObserver::new_with_handler(Box::new(NoopHandler));
    let mut deps = PeerConnectionDependencies::new(&observer);
    let verifier = SSLCertificateVerifier::new_with_handler(Box::new(TestVerifier {
        dropped: dropped.clone(),
    }));
    deps.set_tls_cert_verifier(verifier);

    drop(deps);
    assert!(
        dropped.load(Ordering::SeqCst),
        "SSLCertificateVerifierHandler が解放されていません"
    );
}

#[test]
fn create_and_set_local_description_observers() {
    let _create_obs = CreateSessionDescriptionObserver::new_with_handler(Box::new(NoopHandler));
    let _set_local = SetLocalDescriptionObserver::new_with_handler(Box::new(NoopHandler));
    let _set_remote = SetRemoteDescriptionObserver::new_with_handler(Box::new(NoopHandler));
}

#[test]
fn always_negotiate_data_channels_adds_data_section() {
    fn create_offer_sdp(
        factory: &PeerConnectionFactory,
        config: &PeerConnectionRtcConfiguration,
    ) -> String {
        let observer = PeerConnectionObserver::new_with_handler(Box::new(NoopHandler));
        let pc_deps = PeerConnectionDependencies::new(&observer);
        let pc = PeerConnection::create(factory, config, pc_deps)
            .expect("PeerConnection の生成に失敗しました");

        create_offer(&pc)
    }

    let dec = AudioDecoderFactory::builtin();
    let enc = AudioEncoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps_factory = create_deps(&network, &signaling, &env);
    deps_factory.set_audio_encoder_factory(&enc);
    deps_factory.set_audio_decoder_factory(&dec);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps_factory)
        .expect("PeerConnectionFactory の生成に失敗しました");

    // always_negotiate_data_channels=true かつ DataChannel 未生成でも m=application が含まれる。
    let mut pc_config_on = PeerConnectionRtcConfiguration::new();
    pc_config_on.set_always_negotiate_data_channels(true);
    let sdp_on = create_offer_sdp(&factory, &pc_config_on);
    assert!(
        sdp_on.contains("m=application"),
        "always_negotiate_data_channels=true で SDP に m=application が含まれません: {sdp_on}"
    );

    // 対照実験: デフォルト (false) で DataChannel 未生成なら m=application は含まれない。
    let pc_config_off = PeerConnectionRtcConfiguration::new();
    let sdp_off = create_offer_sdp(&factory, &pc_config_off);
    assert!(
        !sdp_off.contains("m=application"),
        "always_negotiate_data_channels=false で SDP に m=application が含まれました: {sdp_off}"
    );
}

// フィールドトライアルを設定した Environment が PeerConnectionFactory を経由して
// PeerConnection の offer SDP 生成まで届くことを確認する。
#[test]
fn field_trials_reach_offer_sdp() {
    // 音声の m= セクションが含まれる offer SDP を生成する。
    // コーデックが並ばないと a=rtcp-fb が出力されないため、音声のエンコーダー /
    // デコーダーファクトリを設定しておく。
    fn create_offer_sdp(env: &Environment) -> String {
        let enc = AudioEncoderFactory::builtin();
        let dec = AudioDecoderFactory::builtin();
        let apb = AudioProcessingBuilder::new_builtin();
        let mut network = Thread::new_with_socket_server();
        let mut signaling = Thread::new();
        network.start();
        signaling.start();
        let mut deps_factory = create_deps(&network, &signaling, env);
        deps_factory.set_audio_encoder_factory(&enc);
        deps_factory.set_audio_decoder_factory(&dec);
        deps_factory.set_audio_processing_builder(apb);
        // フィールドトライアルを持つ Environment をファクトリに設定する
        deps_factory.set_env(Some(env.clone()));
        deps_factory.enable_media();
        let factory = PeerConnectionFactory::create_modular(deps_factory)
            .expect("PeerConnectionFactory の生成に失敗しました");

        let observer = PeerConnectionObserver::new_with_handler(Box::new(NoopHandler));
        let pc_deps = PeerConnectionDependencies::new(&observer);
        let pc_config = PeerConnectionRtcConfiguration::new();
        let pc = PeerConnection::create(&factory, &pc_config, pc_deps)
            .expect("PeerConnection の生成に失敗しました");
        let init = RtpTransceiverInit::new();
        pc.add_transceiver(MediaType::Audio, &init)
            .expect("AddTransceiver に失敗しました");

        create_offer(&pc)
    }

    // RFC 8888 の輻輳制御フィードバックを offer するフィールドトライアルを有効にする
    let mut env_factory = EnvironmentFactory::new();
    env_factory.set_field_trials(
        FieldTrials::new("WebRTC-RFC8888CongestionControlFeedback/Enabled,offer:true/")
            .expect("FieldTrials の生成に失敗しました"),
    );
    let env = env_factory.create();
    let sdp_on = create_offer_sdp(&env);
    assert!(
        sdp_on.contains("ack ccfb"),
        "フィールドトライアルが offer SDP に反映されていません: {sdp_on}"
    );

    // 対照実験: フィールドトライアルを指定していない Environment では ack ccfb は入らない
    let default_env = Environment::new();
    let sdp_off = create_offer_sdp(&default_env);
    assert!(
        !sdp_off.contains("ack ccfb"),
        "既定の Environment で ack ccfb が入っています: {sdp_off}"
    );
}

// VideoEncoderFactory でカスタムエンコーダーを登録して encode を呼び、
// encode callback が呼ばれることを確認する。
#[test]
fn custom_video_encoder_factory_create_and_encode_calls_callbacks() {
    struct TestVideoEncoderHandler {
        encode_count: i32,
    }
    impl VideoEncoderHandler for TestVideoEncoderHandler {
        fn encode(
            &mut self,
            _frame: VideoFrameRef<'_>,
            frame_types: Option<VideoFrameTypeVectorRef<'_>>,
        ) -> VideoCodecStatus {
            let frame_types = frame_types.expect("frame_types が None です");
            assert_eq!(frame_types.len(), 2);
            assert_eq!(frame_types.get(0), Some(VideoFrameType::Key));
            assert_eq!(frame_types.get(1), Some(VideoFrameType::Delta));
            self.encode_count += 1;
            VideoCodecStatus::Unknown(self.encode_count)
        }
    }

    struct TestVideoEncoderFactoryHandler {
        created: bool,
    }
    impl VideoEncoderFactoryHandler for TestVideoEncoderFactoryHandler {
        fn get_supported_formats(&mut self) -> Vec<SdpVideoFormat> {
            vec![SdpVideoFormat::new("VP8")]
        }
        fn create(
            &mut self,
            env: EnvironmentRef<'_>,
            format: SdpVideoFormatRef<'_>,
        ) -> Option<VideoEncoder> {
            assert!(!env.as_ptr().is_null());
            assert_eq!(
                format
                    .name()
                    .expect("SdpVideoFormatRef::name に失敗しました"),
                "VP8"
            );
            if self.created {
                return None;
            }
            self.created = true;
            Some(VideoEncoder::new_with_handler(Box::new(
                TestVideoEncoderHandler { encode_count: 0 },
            )))
        }
    }

    let factory = VideoEncoderFactory::new_with_handler(Box::new(TestVideoEncoderFactoryHandler {
        created: false,
    }));
    let env = Environment::new();
    let format = SdpVideoFormat::new("VP8");
    let mut encoder = factory
        .create(env.as_ref(), format.as_ref())
        .expect("custom encoder の作成に失敗しました");

    let buffer = I420Buffer::new(2, 2);
    let frame_buffer = buffer.cast_to_video_frame_buffer();
    let frame = VideoFrame::builder(&frame_buffer)
        .set_timestamp_us(123)
        .set_timestamp_rtp(0)
        .build();
    let mut frame_types = VideoFrameTypeVector::new(0);
    frame_types.push(VideoFrameType::Key);
    frame_types.push(VideoFrameType::Delta);

    assert_eq!(
        encoder.encode(frame.as_ref(), Some(frame_types.as_ref())),
        VideoCodecStatus::NoOutput
    );
    assert_eq!(
        encoder.encode(frame.as_ref(), Some(frame_types.as_ref())),
        VideoCodecStatus::Unknown(2)
    );
    assert!(
        factory.create(env.as_ref(), format.as_ref()).is_none(),
        "2 回目の create は None を返す想定です"
    );
}

#[test]
fn custom_video_encoder_get_encoder_info_roundtrip_all_fields() {
    struct TestVideoEncoderHandler;
    impl VideoEncoderHandler for TestVideoEncoderHandler {
        fn get_encoder_info(&mut self) -> VideoEncoderEncoderInfo {
            let mut info = VideoEncoderEncoderInfo::new();
            info.set_implementation_name("encoder-info-full");

            let mut scaling = VideoEncoderScalingSettings::new();
            let mut thresholds = VideoEncoderQpThresholds::new();
            thresholds.set_low(11);
            thresholds.set_high(33);
            scaling.set_thresholds(Some(&thresholds));
            scaling.set_min_pixels_per_frame(12345);
            info.set_scaling_settings(&scaling);

            info.set_requested_resolution_alignment(4);
            info.set_apply_alignment_to_all_simulcast_layers(true);
            info.set_supports_native_handle(true);
            info.set_has_trusted_rate_controller(true);
            info.set_is_hardware_accelerated(true);

            if let Some(mut fps0) = info.fps_allocation_mut(0) {
                fps0.clear();
                fps0.push(128);
                fps0.push(255);
            } else {
                panic!("fps_allocation_mut(0) が取得できません");
            }
            if let Some(mut fps1) = info.fps_allocation_mut(1) {
                fps1.clear();
                fps1.push(64);
            } else {
                panic!("fps_allocation_mut(1) が取得できません");
            }

            let limits0 =
                VideoEncoderResolutionBitrateLimits::new(640 * 360, 100000, 80000, 500000);
            let limits1 =
                VideoEncoderResolutionBitrateLimits::new(1280 * 720, 300000, 200000, 1500000);
            {
                let mut limits = info.resolution_bitrate_limits_mut();
                limits.clear();
                limits.push(&limits0);
                limits.push(&limits1);
            }

            info.set_supports_simulcast(true);
            {
                let mut preferred = info.preferred_pixel_formats_mut();
                preferred.clear();
                preferred.push(VideoFrameBufferKind::I420);
                preferred.push(VideoFrameBufferKind::Nv12);
            }

            info.set_is_qp_trusted(Some(true));
            info.set_min_qp(Some(9));
            let mapped = VideoEncoderResolution::new(1280, 720);
            info.set_mapped_resolution(Some(&mapped));
            info
        }
    }

    let encoder = VideoEncoder::new_with_handler(Box::new(TestVideoEncoderHandler));
    let mut info = encoder.get_encoder_info();

    assert_eq!(
        info.implementation_name()
            .expect("implementation_name の取得に失敗しました"),
        "encoder-info-full"
    );
    assert_eq!(info.requested_resolution_alignment(), 4);
    assert!(info.apply_alignment_to_all_simulcast_layers());
    assert!(info.supports_native_handle());
    assert!(info.has_trusted_rate_controller());
    assert!(info.is_hardware_accelerated());
    assert!(info.supports_simulcast());

    let scaling = info.scaling_settings();
    let thresholds = scaling.thresholds().expect("thresholds が None です");
    assert_eq!(thresholds.low(), 11);
    assert_eq!(thresholds.high(), 33);
    assert_eq!(scaling.min_pixels_per_frame(), 12345);

    let mut fps0 = info
        .fps_allocation_mut(0)
        .expect("fps_allocation_mut(0) が None です");
    assert_eq!(fps0.len(), 2);
    assert_eq!(fps0.get(0), Some(128));
    assert_eq!(fps0.get(1), Some(255));
    assert!(fps0.set(1, 200));
    assert_eq!(fps0.get(1), Some(200));

    let fps1 = info
        .fps_allocation(1)
        .expect("fps_allocation(1) が None です");
    assert_eq!(fps1.len(), 1);
    assert_eq!(fps1.get(0), Some(64));

    {
        let mut limits = info.resolution_bitrate_limits_mut();
        assert_eq!(limits.len(), 2);
        let limits0 = limits
            .get(0)
            .expect("resolution_bitrate_limits[0] が None です");
        assert_eq!(limits0.frame_size_pixels(), 640 * 360);
        assert_eq!(limits0.min_start_bitrate_bps(), 100000);
        assert_eq!(limits0.min_bitrate_bps(), 80000);
        assert_eq!(limits0.max_bitrate_bps(), 500000);

        let replacement =
            VideoEncoderResolutionBitrateLimits::new(1920 * 1080, 500000, 400000, 2500000);
        assert!(
            limits.set(1, &replacement),
            "resolution_bitrate_limits.set(1) が失敗しました"
        );
        let limits1 = limits
            .get(1)
            .expect("resolution_bitrate_limits[1] が None です");
        assert_eq!(limits1.frame_size_pixels(), 1920 * 1080);
        assert_eq!(limits1.min_start_bitrate_bps(), 500000);
        assert_eq!(limits1.min_bitrate_bps(), 400000);
        assert_eq!(limits1.max_bitrate_bps(), 2500000);
    }

    let mut preferred = info.preferred_pixel_formats_mut();
    assert_eq!(preferred.len(), 2);
    assert_eq!(preferred.get(0), Some(VideoFrameBufferKind::I420));
    assert_eq!(preferred.get(1), Some(VideoFrameBufferKind::Nv12));
    assert!(preferred.set(1, VideoFrameBufferKind::I420A));
    assert_eq!(preferred.get(1), Some(VideoFrameBufferKind::I420A));

    assert_eq!(info.is_qp_trusted(), Some(true));
    assert_eq!(info.min_qp(), Some(9));
    let mapped = info
        .mapped_resolution()
        .expect("mapped_resolution が None です");
    assert_eq!(mapped.width(), 1280);
    assert_eq!(mapped.height(), 720);

    let info_text = info.to_string().expect("ToString に失敗しました");
    assert!(!info_text.is_empty(), "ToString の結果が空です");
    assert!(
        info_text.contains("encoder-info-full"),
        "ToString に implementation_name が含まれていません: {}",
        info_text
    );

    let limits = info
        .get_encoder_bitrate_limits_for_resolution(640 * 360)
        .expect("GetEncoderBitrateLimitsForResolution(640x360) が None です");
    assert_eq!(limits.frame_size_pixels(), 640 * 360);
    assert_eq!(limits.min_start_bitrate_bps(), 100000);
    assert_eq!(limits.min_bitrate_bps(), 80000);
    assert_eq!(limits.max_bitrate_bps(), 500000);

    info.set_is_qp_trusted(None);
    assert_eq!(info.is_qp_trusted(), None);
    info.set_min_qp(None);
    assert_eq!(info.min_qp(), None);
    info.set_mapped_resolution(None);
    assert!(info.mapped_resolution().is_none());

    let mut scaling_none = VideoEncoderScalingSettings::new();
    scaling_none.set_thresholds(None);
    info.set_scaling_settings(&scaling_none);
    assert!(info.scaling_settings().thresholds().is_none());
}

#[test]
fn video_encoder_resolution_bitrate_limits_vector_get_mut() {
    let mut info = VideoEncoderEncoderInfo::new();
    {
        let mut limits = info.resolution_bitrate_limits_mut();
        limits.clear();
        limits.push(&VideoEncoderResolutionBitrateLimits::new(
            640 * 360,
            100_000,
            80_000,
            500_000,
        ));
    }

    // VideoEncoderResolutionBitrateLimitsVectorRefMut の get_mut で取得したハンドル越しに
    // 要素を書き換えられることを確認する。
    {
        let mut limits = info.resolution_bitrate_limits_mut();
        let mut element = limits.get_mut(0).expect("要素が存在する想定");
        element.set_max_bitrate_bps(600_000);
        element.set_min_bitrate_bps(90_000);
        assert_eq!(element.max_bitrate_bps(), 600_000);
        assert_eq!(element.min_bitrate_bps(), 90_000);

        // 範囲外の index では None を返すことを確認する。
        assert!(limits.get_mut(1).is_none());
    }
    // 書き換えが所有型に反映されていることを確認する。
    {
        let limits = info.resolution_bitrate_limits();
        let element = limits.get(0).expect("要素が存在する想定");
        assert_eq!(element.max_bitrate_bps(), 600_000);
        assert_eq!(element.min_bitrate_bps(), 90_000);
    }
}

#[test]
fn video_encoder_factory_get_supported_formats_returns_owned_formats() {
    struct TestVideoEncoderFactoryHandler;
    impl VideoEncoderFactoryHandler for TestVideoEncoderFactoryHandler {
        fn get_supported_formats(&mut self) -> Vec<SdpVideoFormat> {
            let mut h264 = SdpVideoFormat::new("H264");
            h264.parameters_mut().set("profile-level-id", "42e01f");
            let mut vp8 = SdpVideoFormat::new("VP8");
            vp8.parameters_mut().set("x-google-start-bitrate", "300");
            vec![h264, vp8]
        }
        fn create(
            &mut self,
            env: EnvironmentRef<'_>,
            _format: SdpVideoFormatRef<'_>,
        ) -> Option<VideoEncoder> {
            assert!(!env.as_ptr().is_null());
            None
        }
    }

    let factory = VideoEncoderFactory::new_with_handler(Box::new(TestVideoEncoderFactoryHandler));
    let formats = factory.get_supported_formats();
    assert_eq!(formats.len(), 2);
    assert_eq!(
        formats[0].name().expect("name の取得に失敗しました"),
        "H264"
    );
    assert_eq!(formats[1].name().expect("name の取得に失敗しました"), "VP8");

    let params: std::collections::HashMap<String, String> = formats
        .first()
        .expect("先頭フォーマットが存在しません")
        .as_ref()
        .parameters()
        .iter()
        .collect();
    assert_eq!(
        params.get("profile-level-id").map(String::as_str),
        Some("42e01f")
    );
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[test]
fn objc_video_encoder_factory_bridge_works() {
    let objc_factory = unsafe { ffi::webrtc_objc_RTCDefaultVideoEncoderFactory_new() };
    assert!(
        !objc_factory.is_null(),
        "webrtc_objc_RTCDefaultVideoEncoderFactory_new が null を返しました"
    );

    let native_unique = unsafe { ffi::webrtc_ObjCToNativeVideoEncoderFactory(objc_factory) };
    assert!(
        !native_unique.is_null(),
        "webrtc_ObjCToNativeVideoEncoderFactory が null を返しました"
    );

    let native = unsafe { ffi::webrtc_VideoEncoderFactory_unique_get(native_unique) };
    assert!(
        !native.is_null(),
        "webrtc_VideoEncoderFactory_unique_get が null を返しました"
    );

    let formats = unsafe { ffi::webrtc_VideoEncoderFactory_GetSupportedFormats(native) };
    assert!(
        !formats.is_null(),
        "webrtc_VideoEncoderFactory_GetSupportedFormats が null を返しました"
    );
    let size = unsafe { ffi::webrtc_SdpVideoFormat_vector_size(formats) };
    assert!(size >= 0, "フォーマット数が不正です: {size}");

    unsafe {
        ffi::webrtc_SdpVideoFormat_vector_delete(formats);
        ffi::webrtc_VideoEncoderFactory_unique_delete(native_unique);
        ffi::webrtc_objc_RTCVideoEncoderFactory_release(objc_factory);
    }
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[test]
fn objc_video_decoder_factory_bridge_works() {
    let objc_factory = unsafe { ffi::webrtc_objc_RTCDefaultVideoDecoderFactory_new() };
    assert!(
        !objc_factory.is_null(),
        "webrtc_objc_RTCDefaultVideoDecoderFactory_new が null を返しました"
    );

    let native_unique = unsafe { ffi::webrtc_ObjCToNativeVideoDecoderFactory(objc_factory) };
    assert!(
        !native_unique.is_null(),
        "webrtc_ObjCToNativeVideoDecoderFactory が null を返しました"
    );

    let native = unsafe { ffi::webrtc_VideoDecoderFactory_unique_get(native_unique) };
    assert!(
        !native.is_null(),
        "webrtc_VideoDecoderFactory_unique_get が null を返しました"
    );

    let formats = unsafe { ffi::webrtc_VideoDecoderFactory_GetSupportedFormats(native) };
    assert!(
        !formats.is_null(),
        "webrtc_VideoDecoderFactory_GetSupportedFormats が null を返しました"
    );
    let size = unsafe { ffi::webrtc_SdpVideoFormat_vector_size(formats) };
    assert!(size >= 0, "フォーマット数が不正です: {size}");

    unsafe {
        ffi::webrtc_SdpVideoFormat_vector_delete(formats);
        ffi::webrtc_VideoDecoderFactory_unique_delete(native_unique);
        ffi::webrtc_objc_RTCVideoDecoderFactory_release(objc_factory);
    }
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[test]
fn video_encoder_factory_from_objc_default_works() {
    let factory = VideoEncoderFactory::from_objc_default()
        .expect("VideoEncoderFactory::from_objc_default が None を返しました");
    let _formats = factory.get_supported_formats();
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[test]
fn video_decoder_factory_from_objc_default_works() {
    let factory = VideoDecoderFactory::from_objc_default()
        .expect("VideoDecoderFactory::from_objc_default が None を返しました");
    let _formats = factory.get_supported_formats();
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[test]
fn objc_video_encoder_factory_release_no_retain_leak() {
    let objc_factory = unsafe { ffi::webrtc_objc_RTCDefaultVideoEncoderFactory_new() };
    assert!(
        !objc_factory.is_null(),
        "webrtc_objc_RTCDefaultVideoEncoderFactory_new が null を返しました"
    );

    // new が +1 のみを返していれば参照カウントは 1、二重リテインがあれば 2 になる
    let retain_count = unsafe { ffi::objc_NSObject_retainCount(objc_factory.cast()) };
    assert_eq!(
        retain_count, 1,
        "エンコーダーファクトリのリテインリークを検出しました: retain_count={}",
        retain_count
    );

    unsafe { ffi::webrtc_objc_RTCVideoEncoderFactory_release(objc_factory) };
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[test]
fn objc_video_decoder_factory_release_no_retain_leak() {
    let objc_factory = unsafe { ffi::webrtc_objc_RTCDefaultVideoDecoderFactory_new() };
    assert!(
        !objc_factory.is_null(),
        "webrtc_objc_RTCDefaultVideoDecoderFactory_new が null を返しました"
    );

    // new が +1 のみを返していれば参照カウントは 1、二重リテインがあれば 2 になる
    let retain_count = unsafe { ffi::objc_NSObject_retainCount(objc_factory.cast()) };
    assert_eq!(
        retain_count, 1,
        "デコーダーファクトリのリテインリークを検出しました: retain_count={}",
        retain_count
    );

    unsafe { ffi::webrtc_objc_RTCVideoDecoderFactory_release(objc_factory) };
}

#[cfg(not(any(target_os = "macos", target_os = "ios")))]
#[test]
fn objc_video_factory_functions_return_null_on_non_apple() {
    let enc_objc = unsafe { ffi::webrtc_objc_RTCDefaultVideoEncoderFactory_new() };
    assert!(
        enc_objc.is_null(),
        "非 Apple プラットフォームでは encoder objc factory が null になること"
    );
    let enc_native = unsafe {
        ffi::webrtc_ObjCToNativeVideoEncoderFactory(std::ptr::null_mut::<
            ffi::webrtc_objc_RTCVideoEncoderFactory,
        >())
    };
    assert!(
        enc_native.is_null(),
        "非 Apple プラットフォームでは encoder native factory が null になること"
    );
    unsafe {
        ffi::webrtc_objc_RTCVideoEncoderFactory_release(std::ptr::null_mut::<
            ffi::webrtc_objc_RTCVideoEncoderFactory,
        >())
    };

    let dec_objc = unsafe { ffi::webrtc_objc_RTCDefaultVideoDecoderFactory_new() };
    assert!(
        dec_objc.is_null(),
        "非 Apple プラットフォームでは decoder objc factory が null になること"
    );
    let dec_native = unsafe {
        ffi::webrtc_ObjCToNativeVideoDecoderFactory(std::ptr::null_mut::<
            ffi::webrtc_objc_RTCVideoDecoderFactory,
        >())
    };
    assert!(
        dec_native.is_null(),
        "非 Apple プラットフォームでは decoder native factory が null になること"
    );
    unsafe {
        ffi::webrtc_objc_RTCVideoDecoderFactory_release(std::ptr::null_mut::<
            ffi::webrtc_objc_RTCVideoDecoderFactory,
        >())
    };
}

#[test]
fn video_decoder_factory_get_supported_formats_returns_owned_formats() {
    struct TestVideoDecoderFactoryHandler;
    impl VideoDecoderFactoryHandler for TestVideoDecoderFactoryHandler {
        fn get_supported_formats(&mut self) -> Vec<SdpVideoFormat> {
            let mut h264 = SdpVideoFormat::new("H264");
            h264.parameters_mut().set("packetization-mode", "1");
            vec![h264]
        }
        fn create(
            &mut self,
            env: EnvironmentRef<'_>,
            _format: SdpVideoFormatRef<'_>,
        ) -> Option<VideoDecoder> {
            assert!(!env.as_ptr().is_null());
            None
        }
    }

    let factory = VideoDecoderFactory::new_with_handler(Box::new(TestVideoDecoderFactoryHandler));
    let formats = factory.get_supported_formats();
    assert_eq!(formats.len(), 1);
    assert_eq!(
        formats[0].name().expect("name の取得に失敗しました"),
        "H264"
    );
    let params: std::collections::HashMap<String, String> = formats
        .first()
        .expect("先頭フォーマットが存在しません")
        .as_ref()
        .parameters()
        .iter()
        .collect();
    assert_eq!(
        params.get("packetization-mode").map(String::as_str),
        Some("1")
    );
}

#[test]
fn video_encoder_factory_create_calls_create_callback() {
    struct TestVideoEncoderFactoryHandler {
        called: std::sync::Arc<std::sync::atomic::AtomicBool>,
    }
    impl VideoEncoderFactoryHandler for TestVideoEncoderFactoryHandler {
        fn get_supported_formats(&mut self) -> Vec<SdpVideoFormat> {
            vec![SdpVideoFormat::new("H264")]
        }
        fn create(
            &mut self,
            env: EnvironmentRef<'_>,
            format: SdpVideoFormatRef<'_>,
        ) -> Option<VideoEncoder> {
            self.called.store(true, std::sync::atomic::Ordering::SeqCst);
            assert!(!env.as_ptr().is_null());
            assert_eq!(
                format
                    .name()
                    .expect("SdpVideoFormatRef::name に失敗しました"),
                "H264"
            );
            Some(VideoEncoder::new_with_handler(Box::new(NoopHandler)))
        }
    }

    let called = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let factory = VideoEncoderFactory::new_with_handler(Box::new(TestVideoEncoderFactoryHandler {
        called: called.clone(),
    }));
    let env = Environment::new();
    let format = SdpVideoFormat::new("H264");
    let encoder = factory.create(env.as_ref(), format.as_ref());
    assert!(encoder.is_some(), "create が None を返しました");
    assert!(
        called.load(std::sync::atomic::Ordering::SeqCst),
        "create callback が呼ばれていません"
    );
}

#[test]
fn video_decoder_factory_create_calls_create_callback() {
    struct TestVideoDecoderFactoryHandler {
        called: std::sync::Arc<std::sync::atomic::AtomicBool>,
    }
    impl VideoDecoderFactoryHandler for TestVideoDecoderFactoryHandler {
        fn get_supported_formats(&mut self) -> Vec<SdpVideoFormat> {
            vec![SdpVideoFormat::new("H264")]
        }
        fn create(
            &mut self,
            env: EnvironmentRef<'_>,
            format: SdpVideoFormatRef<'_>,
        ) -> Option<VideoDecoder> {
            self.called.store(true, std::sync::atomic::Ordering::SeqCst);
            assert!(!env.as_ptr().is_null());
            assert_eq!(
                format
                    .name()
                    .expect("SdpVideoFormatRef::name に失敗しました"),
                "H264"
            );
            Some(VideoDecoder::new_with_handler(Box::new(NoopHandler)))
        }
    }

    let called = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let factory = VideoDecoderFactory::new_with_handler(Box::new(TestVideoDecoderFactoryHandler {
        called: called.clone(),
    }));
    let env = Environment::new();
    let format = SdpVideoFormat::new("H264");
    let decoder = factory.create(env.as_ref(), format.as_ref());
    assert!(decoder.is_some(), "create が None を返しました");
    assert!(
        called.load(std::sync::atomic::Ordering::SeqCst),
        "create callback が呼ばれていません"
    );
}

// VideoEncoder で encode を呼び、encoded_image と codec_specific_info を受け取れることを確認する。
#[test]
fn custom_video_encoder_register_and_encode_calls_encoded_image_and_codec_specific_info() {
    #[derive(Default)]
    struct State {
        callback_ptr: Option<VideoEncoderEncodedImageCallbackPtr>,
        register_called: bool,
        encode_called: bool,
        on_encoded_image_called: bool,
        order: Vec<&'static str>,
    }

    #[derive(Clone, Copy)]
    struct StatePtr(*mut State);
    unsafe impl Send for StatePtr {}
    impl StatePtr {
        unsafe fn get_mut<'a>(&self) -> &'a mut State {
            unsafe { &mut *self.0 }
        }
    }

    struct TestVideoEncoderHandler {
        state_ptr: StatePtr,
    }
    impl VideoEncoderHandler for TestVideoEncoderHandler {
        fn register_encode_complete_callback(
            &mut self,
            callback: Option<VideoEncoderEncodedImageCallbackRefMut<'_>>,
        ) -> VideoCodecStatus {
            let callback = callback.expect("register 側 callback が None です");
            let state = unsafe { self.state_ptr.get_mut() };
            state.register_called = true;
            state.order.push("register");
            state.callback_ptr =
                Some(unsafe { VideoEncoderEncodedImageCallbackPtr::from_mut(&callback) });
            VideoCodecStatus::Ok
        }

        fn encode(
            &mut self,
            _frame: VideoFrameRef<'_>,
            _frame_types: Option<VideoFrameTypeVectorRef<'_>>,
        ) -> VideoCodecStatus {
            {
                let state = unsafe { self.state_ptr.get_mut() };
                state.encode_called = true;
                state.order.push("encode");
            }

            let callback_ptr = {
                let state = unsafe { self.state_ptr.get_mut() };
                state
                    .callback_ptr
                    .expect("encode 側 callback_ptr が未設定です")
            };

            let buffer = EncodedImageBuffer::from_bytes(&[1, 2, 3, 4]);
            let mut image = EncodedImage::new();
            image.set_encoded_data(&buffer);
            image.set_rtp_timestamp(12345);
            image.set_encoded_width(640);
            image.set_encoded_height(360);
            image.set_frame_type(VideoFrameType::Key);
            image.set_qp(31);

            let mut codec_specific_info = CodecSpecificInfo::new();
            codec_specific_info.set_codec_type(VideoCodecType::H264);
            codec_specific_info.set_end_of_picture(true);
            codec_specific_info.set_h264_packetization_mode(H264PacketizationMode::SingleNalUnit);
            codec_specific_info.set_h264_temporal_idx(2);
            codec_specific_info.set_h264_base_layer_sync(true);
            codec_specific_info.set_h264_idr_frame(true);

            let result = unsafe {
                callback_ptr.on_encoded_image(image.as_ref(), Some(codec_specific_info.as_ref()))
            };
            assert_eq!(
                result.error(),
                VideoEncoderEncodedImageCallbackResultError::Ok
            );
            assert_eq!(result.frame_id(), 9999);
            assert!(!result.drop_next_frame());
            VideoCodecStatus::Unknown(88)
        }
    }

    struct TestEncodedImageCallbackHandler {
        state_ptr: StatePtr,
    }
    impl VideoEncoderEncodedImageCallbackHandler for TestEncodedImageCallbackHandler {
        fn on_encoded_image(
            &mut self,
            image: EncodedImageRef<'_>,
            codec_specific_info: Option<CodecSpecificInfoRef<'_>>,
        ) -> VideoEncoderEncodedImageCallbackResult {
            let state = unsafe { self.state_ptr.get_mut() };
            state.on_encoded_image_called = true;
            state.order.push("on_encoded_image");

            let encoded_data = image.encoded_data().expect("encoded_data が None です");
            assert_eq!(encoded_data.data(), [1, 2, 3, 4]);
            assert_eq!(encoded_data.data().len(), 4);
            assert_eq!(image.rtp_timestamp(), 12345);
            assert_eq!(image.encoded_width(), 640);
            assert_eq!(image.encoded_height(), 360);
            assert_eq!(image.frame_type(), VideoFrameType::Key);
            assert_eq!(image.qp(), 31);

            let codec_specific_info =
                codec_specific_info.expect("codec_specific_info が None です");
            assert_eq!(codec_specific_info.codec_type(), VideoCodecType::H264);
            assert!(codec_specific_info.end_of_picture());
            assert_eq!(
                codec_specific_info.h264_packetization_mode(),
                H264PacketizationMode::SingleNalUnit
            );
            assert_eq!(codec_specific_info.h264_temporal_idx(), 2);
            assert!(codec_specific_info.h264_base_layer_sync());
            assert!(codec_specific_info.h264_idr_frame());
            VideoEncoderEncodedImageCallbackResult::new_with_frame_id(
                VideoEncoderEncodedImageCallbackResultError::Ok,
                9999,
            )
        }
    }

    let mut state = Box::new(State::default());
    let state_ptr = StatePtr((&mut *state) as *mut State);
    let mut encoder =
        VideoEncoder::new_with_handler(Box::new(TestVideoEncoderHandler { state_ptr }));
    let mut encoded_image_callback = VideoEncoderEncodedImageCallback::new_with_handler(Box::new(
        TestEncodedImageCallbackHandler { state_ptr },
    ));

    assert_eq!(
        encoder.register_encode_complete_callback(Some(encoded_image_callback.as_mut())),
        VideoCodecStatus::Ok
    );

    let buffer = I420Buffer::new(2, 2);
    let frame_buffer = buffer.cast_to_video_frame_buffer();
    let frame = VideoFrame::builder(&frame_buffer)
        .set_timestamp_us(123)
        .set_timestamp_rtp(0)
        .build();
    assert_eq!(
        encoder.encode(frame.as_ref(), None),
        VideoCodecStatus::Unknown(88)
    );

    assert!(state.register_called, "register が呼ばれていません");
    assert!(state.encode_called, "encode が呼ばれていません");
    assert!(
        state.on_encoded_image_called,
        "on_encoded_image が呼ばれていません"
    );
    assert_eq!(
        state.order,
        vec!["register", "encode", "on_encoded_image"],
        "呼び出し順が不正です"
    );
}

#[test]
fn simulcast_encoder_adapter_new_works() {
    let env = Environment::new();
    let primary_factory = VideoEncoderFactory::builtin();
    let format = SdpVideoFormat::new("VP8");

    let _adapter =
        SimulcastEncoderAdapter::new(env.as_ref(), &primary_factory, None, format.as_ref());
}

#[test]
fn simulcast_encoder_adapter_cast_to_video_encoder_works() {
    let env = Environment::new();
    let primary_factory = VideoEncoderFactory::builtin();
    let format = SdpVideoFormat::new("VP8");

    let adapter =
        SimulcastEncoderAdapter::new(env.as_ref(), &primary_factory, None, format.as_ref());
    let encoder = adapter.cast_to_video_encoder();
    let info = encoder.get_encoder_info();
    let _ = info
        .implementation_name()
        .expect("implementation_name の取得に失敗しました");
}

// VideoDecoderFactory の create callback と、VideoDecoder の decode callback が呼ばれることを確認する。
#[test]
fn custom_video_decoder_factory_create_and_decode_calls_callbacks() {
    struct TestVideoDecoderHandler {
        decode_count: i32,
    }
    impl VideoDecoderHandler for TestVideoDecoderHandler {
        fn decode(
            &mut self,
            input_image: EncodedImageRef<'_>,
            render_time_ms: i64,
        ) -> VideoCodecStatus {
            assert!(input_image.encoded_data().is_none());
            assert_eq!(render_time_ms, 456);
            self.decode_count += 1;
            VideoCodecStatus::Unknown(self.decode_count)
        }
    }

    struct TestVideoDecoderFactoryHandler {
        created: bool,
    }
    impl VideoDecoderFactoryHandler for TestVideoDecoderFactoryHandler {
        fn get_supported_formats(&mut self) -> Vec<SdpVideoFormat> {
            vec![SdpVideoFormat::new("VP8")]
        }
        fn create(
            &mut self,
            env: EnvironmentRef<'_>,
            _format: SdpVideoFormatRef<'_>,
        ) -> Option<VideoDecoder> {
            assert!(!env.as_ptr().is_null());
            if self.created {
                return None;
            }
            self.created = true;
            Some(VideoDecoder::new_with_handler(Box::new(
                TestVideoDecoderHandler { decode_count: 0 },
            )))
        }
    }

    let factory = VideoDecoderFactory::new_with_handler(Box::new(TestVideoDecoderFactoryHandler {
        created: false,
    }));
    let env = Environment::new();
    let format = SdpVideoFormat::new("VP8");
    let mut decoder = factory
        .create(env.as_ref(), format.as_ref())
        .expect("custom decoder の作成に失敗しました");
    let image = EncodedImage::new();

    assert_eq!(
        decoder.decode(image.as_ref(), 456),
        VideoCodecStatus::NoOutput
    );
    assert_eq!(
        decoder.decode(image.as_ref(), 456),
        VideoCodecStatus::Unknown(2)
    );
    assert!(
        factory.create(env.as_ref(), format.as_ref()).is_none(),
        "2 回目の create は None を返す想定です"
    );
}

#[test]
fn video_decoder_handler_register_decode_complete_callback_accepts_none_and_some() {
    struct TestVideoDecoderHandler {
        called_with_none: bool,
        called_with_some: bool,
    }
    impl VideoDecoderHandler for TestVideoDecoderHandler {
        fn register_decode_complete_callback(
            &mut self,
            callback: Option<VideoDecoderDecodedImageCallbackPtr>,
        ) -> VideoCodecStatus {
            if callback.is_some() {
                self.called_with_some = true;
            } else {
                self.called_with_none = true;
            }
            VideoCodecStatus::Ok
        }
    }

    let mut handler = TestVideoDecoderHandler {
        called_with_none: false,
        called_with_some: false,
    };
    assert_eq!(
        handler.register_decode_complete_callback(None),
        VideoCodecStatus::Ok
    );
    // このテストでは callback を呼び出さず Option::Some 経路だけを確認する。
    let dummy_callback = VideoDecoderDecodedImageCallbackPtr::from_raw(NonNull::dangling());
    assert_eq!(
        handler.register_decode_complete_callback(Some(dummy_callback)),
        VideoCodecStatus::Ok
    );
    assert!(handler.called_with_none);
    assert!(handler.called_with_some);
}

// get_decoder_info() が返す implementation_name() が、設定した文字列と一致することを確認する
#[test]
fn custom_video_decoder_get_decoder_info_name_experiment() {
    struct TestVideoDecoderHandler {
        expected: String,
    }
    impl VideoDecoderHandler for TestVideoDecoderHandler {
        fn get_decoder_info(&mut self) -> VideoDecoderDecoderInfo {
            let mut info = VideoDecoderDecoderInfo::new();
            info.set_implementation_name(&self.expected);
            info.set_is_hardware_accelerated(false);
            info
        }
    }

    let expected = "decoder-info-name-".repeat(128);
    let decoder = VideoDecoder::new_with_handler(Box::new(TestVideoDecoderHandler {
        expected: expected.clone(),
    }));

    for _ in 0..100 {
        let info = decoder.get_decoder_info();
        assert_eq!(
            info.implementation_name()
                .expect("implementation_name の取得に失敗しました"),
            expected,
            "GetDecoderInfo の implementation_name が不一致になりました"
        );
        assert!(!info.is_hardware_accelerated());
    }
}

#[test]
fn create_local_media_stream_returns_requested_id() {
    let dec = AudioDecoderFactory::builtin();
    let enc = AudioEncoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps_factory = create_deps(&network, &signaling, &env);
    deps_factory.set_audio_encoder_factory(&enc);
    deps_factory.set_audio_decoder_factory(&dec);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps_factory)
        .expect("PeerConnectionFactory の生成に失敗しました");

    let stream = factory
        .create_local_media_stream("stream-0")
        .expect("CreateLocalMediaStream が失敗しました");
    assert_eq!(
        stream.id().expect("MediaStream id の取得に失敗しました"),
        "stream-0"
    );
}

#[test]
fn media_stream_track_round_trip() {
    let dec_audio = AudioDecoderFactory::builtin();
    let enc_audio = AudioEncoderFactory::builtin();
    let enc_video = VideoEncoderFactory::builtin();
    let dec_video = VideoDecoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps_factory = create_deps(&network, &signaling, &env);
    deps_factory.set_audio_encoder_factory(&enc_audio);
    deps_factory.set_audio_decoder_factory(&dec_audio);
    deps_factory.set_video_encoder_factory(enc_video);
    deps_factory.set_video_decoder_factory(dec_video);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps_factory)
        .expect("PeerConnectionFactory の生成に失敗しました");

    let stream = factory
        .create_local_media_stream("stream-1")
        .expect("CreateLocalMediaStream が失敗しました");
    let audio_options = AudioOptions::new();
    let audio_source = factory
        .create_audio_source(&audio_options)
        .expect("AudioSource の生成に失敗しました");
    let audio_track = factory
        .create_audio_track(&audio_source, "audio-track-0")
        .expect("AudioTrack の生成に失敗しました");
    let video_source = AdaptedVideoTrackSource::new();
    let vts = video_source.cast_to_video_track_source();
    let video_track = factory
        .create_video_track(&vts, "video-track-0")
        .expect("VideoTrack の生成に失敗しました");

    assert!(stream.audio_tracks().is_empty());
    assert!(stream.video_tracks().is_empty());
    assert!(stream.add_audio_track(&audio_track));
    assert!(stream.add_video_track(&video_track));

    let audio_tracks = stream.audio_tracks();
    let video_tracks = stream.video_tracks();
    assert_eq!(audio_tracks.len(), 1);
    assert_eq!(video_tracks.len(), 1);

    let found_audio = stream
        .find_audio_track("audio-track-0")
        .expect("FindAudioTrack が None を返しました");
    let found_video = stream
        .find_video_track("video-track-0")
        .expect("FindVideoTrack が None を返しました");
    assert_eq!(
        found_audio
            .cast_to_media_stream_track()
            .id()
            .expect("audio track id の取得に失敗しました"),
        "audio-track-0"
    );
    assert_eq!(
        found_video
            .cast_to_media_stream_track()
            .id()
            .expect("video track id の取得に失敗しました"),
        "video-track-0"
    );
    assert!(stream.find_audio_track("audio-track-unknown").is_none());
    assert!(stream.find_video_track("video-track-unknown").is_none());

    assert!(stream.remove_audio_track(&audio_track));
    assert!(stream.remove_video_track(&video_track));
    assert!(stream.find_audio_track("audio-track-0").is_none());
    assert!(stream.find_video_track("video-track-0").is_none());
}

#[test]
fn audio_options_set_and_get_options() {
    // 未設定の AudioOptions はすべての getter が None を返すことを検証する
    let options = AudioOptions::new();
    assert_eq!(options.echo_cancellation(), None);
    assert_eq!(options.auto_gain_control(), None);
    assert_eq!(options.noise_suppression(), None);
    assert_eq!(options.highpass_filter(), None);
    assert_eq!(options.stereo_swapping(), None);
    assert_eq!(options.audio_jitter_buffer_max_packets(), None);
    assert_eq!(options.audio_jitter_buffer_fast_accelerate(), None);
    assert_eq!(options.audio_jitter_buffer_min_delay_ms(), None);

    // 全フィールドに設定した値が getter で取得できることを検証する
    let mut options = AudioOptions::new();
    options.set_echo_cancellation(Some(false));
    options.set_auto_gain_control(Some(true));
    options.set_noise_suppression(Some(false));
    options.set_highpass_filter(Some(true));
    options.set_stereo_swapping(Some(false));
    options.set_audio_jitter_buffer_max_packets(Some(50));
    options.set_audio_jitter_buffer_fast_accelerate(Some(true));
    options.set_audio_jitter_buffer_min_delay_ms(Some(100));
    assert_eq!(options.echo_cancellation(), Some(false));
    assert_eq!(options.auto_gain_control(), Some(true));
    assert_eq!(options.noise_suppression(), Some(false));
    assert_eq!(options.highpass_filter(), Some(true));
    assert_eq!(options.stereo_swapping(), Some(false));
    assert_eq!(options.audio_jitter_buffer_max_packets(), Some(50));
    assert_eq!(options.audio_jitter_buffer_fast_accelerate(), Some(true));
    assert_eq!(options.audio_jitter_buffer_min_delay_ms(), Some(100));

    // 未設定 (None) に戻せば getter が None に戻ることを検証する
    options.set_echo_cancellation(None);
    options.set_audio_jitter_buffer_max_packets(None);
    assert_eq!(options.echo_cancellation(), None);
    assert_eq!(options.audio_jitter_buffer_max_packets(), None);
}

#[test]
fn create_audio_source_with_audio_options() {
    // 設定付きの AudioOptions を渡して AudioSource を生成できることを検証する
    let dec = AudioDecoderFactory::builtin();
    let enc = AudioEncoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps_factory = create_deps(&network, &signaling, &env);
    deps_factory.set_audio_encoder_factory(&enc);
    deps_factory.set_audio_decoder_factory(&dec);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps_factory)
        .expect("PeerConnectionFactory の生成に失敗しました");

    let mut options = AudioOptions::new();
    options.set_echo_cancellation(Some(false));
    options.set_auto_gain_control(Some(false));
    options.set_noise_suppression(Some(false));
    options.set_highpass_filter(Some(false));
    factory
        .create_audio_source(&options)
        .expect("AudioSource の生成に失敗しました");
}

#[test]
fn create_audio_source_with_default_audio_options() {
    // 何も設定しない AudioOptions を渡しても、AudioSource を生成できることを検証する
    let dec = AudioDecoderFactory::builtin();
    let enc = AudioEncoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps_factory = create_deps(&network, &signaling, &env);
    deps_factory.set_audio_encoder_factory(&enc);
    deps_factory.set_audio_decoder_factory(&dec);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps_factory)
        .expect("PeerConnectionFactory の生成に失敗しました");

    let options = AudioOptions::new();
    factory
        .create_audio_source(&options)
        .expect("AudioSource の生成に失敗しました");
}

#[test]
fn audio_refcounted_wrappers_clone() {
    // 参照カウントで実体を共有する音声関連の型を複製しても、元のハンドルを drop した後に使えることを確認する。
    let dec = AudioDecoderFactory::builtin();
    let enc = AudioEncoderFactory::builtin();
    let dec_clone = dec.clone();
    let enc_clone = enc.clone();
    // 同じ実体を指していることを、実体を取り出すポインタの一致で確認する。
    assert_eq!(
        dec.as_ptr(),
        dec_clone.as_ptr(),
        "AudioDecoderFactory の clone が別の実体を指しています"
    );
    assert_eq!(
        enc.as_ptr(),
        enc_clone.as_ptr(),
        "AudioEncoderFactory の clone が別の実体を指しています"
    );

    // 元のファクトリを drop しても、clone を使って PeerConnectionFactory を組み立てられることを確認する。
    drop(dec);
    drop(enc);
    let apb = AudioProcessingBuilder::new_builtin();
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let env = Environment::new();
    let mut deps_factory = create_deps(&network, &signaling, &env);
    deps_factory.set_audio_encoder_factory(&enc_clone);
    deps_factory.set_audio_decoder_factory(&dec_clone);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps_factory)
        .expect("PeerConnectionFactory の生成に失敗しました");

    // AudioTrackSource の clone。
    let options = AudioOptions::new();
    let source = factory
        .create_audio_source(&options)
        .expect("AudioSource の生成に失敗しました");
    let source_clone = source.clone();
    assert_eq!(
        source.as_ptr(),
        source_clone.as_ptr(),
        "AudioTrackSource の clone が別の実体を指しています"
    );

    // AudioTrack の clone。
    let track = factory
        .create_audio_track(&source, "audio-track-clone")
        .expect("AudioTrack の生成に失敗しました");
    let track_clone = track.clone();
    assert_eq!(
        track.as_refcounted_ptr(),
        track_clone.as_refcounted_ptr(),
        "AudioTrack の clone が別の実体を指しています"
    );

    // clone 経由の操作が元のハンドルから見えることを確認する。
    assert!(
        track_clone.cast_to_media_stream_track().set_enabled(false),
        "clone した AudioTrack の set_enabled が失敗しました"
    );
    assert!(
        !track.cast_to_media_stream_track().enabled(),
        "clone 経由の set_enabled が元の AudioTrack に反映されていません"
    );

    // 元のハンドルを drop しても clone が使えることを確認する。
    drop(track);
    drop(source);
    assert!(
        !track_clone.cast_to_media_stream_track().enabled(),
        "元の AudioTrack の drop 後に clone が使えません"
    );
    factory
        .create_audio_track(&source_clone, "audio-track-clone-after-drop")
        .expect("元の AudioTrackSource の drop 後に clone が使えません");
}

/// 音声トラックのテスト用に PeerConnectionFactory と依存するスレッド・ファクトリを保持する。
struct AudioTestFactory {
    /// テスト対象の PeerConnectionFactory。
    factory: PeerConnectionFactory,
    // ファクトリより後に破棄するため、factory より後ろに宣言する。
    /// ファクトリが利用するネットワークスレッド。
    _network: Thread,
    /// ファクトリが利用するシグナリングスレッド。
    _signaling: Thread,
    /// テストで生成した音声エンコーダーファクトリ。
    _audio_encoder_factory: AudioEncoderFactory,
    /// テストで生成した音声デコーダーファクトリ。
    _audio_decoder_factory: AudioDecoderFactory,
}

/// 音声トラックを生成できる PeerConnectionFactory をテスト用に準備する。
fn create_audio_test_factory() -> AudioTestFactory {
    let audio_decoder_factory = AudioDecoderFactory::builtin();
    let audio_encoder_factory = AudioEncoderFactory::builtin();
    let audio_processing_builder = AudioProcessingBuilder::new_builtin();
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    let environment = Environment::new();
    let mut deps = create_deps(&network, &signaling, &environment);
    deps.set_audio_encoder_factory(&audio_encoder_factory);
    deps.set_audio_decoder_factory(&audio_decoder_factory);
    deps.set_audio_processing_builder(audio_processing_builder);
    deps.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps)
        .expect("PeerConnectionFactory の生成に失敗しました");
    AudioTestFactory {
        factory,
        _network: network,
        _signaling: signaling,
        _audio_encoder_factory: audio_encoder_factory,
        _audio_decoder_factory: audio_decoder_factory,
    }
}

/// テスト用の音声ソースハンドラが受け取るイベント。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AudioSourceEvent {
    /// sink が登録された。中身は登録された sink。
    AddSink(AudioTrackSinkPtr),
    /// sink の登録が解除された。中身は解除された sink。
    RemoveSink(AudioTrackSinkPtr),
}

/// テスト用の音声ソースハンドラが共有する状態。
struct TestAudioSourceShared {
    /// 登録中の sink 一覧。
    sinks: Mutex<Vec<AudioTrackSinkPtr>>,
    /// sink の登録・解除をテストへ通知するチャネル。
    events_tx: mpsc::Sender<AudioSourceEvent>,
}

impl TestAudioSourceShared {
    /// 共有状態と、イベントを受け取るチャネルを生成する。
    fn new() -> (Arc<Self>, mpsc::Receiver<AudioSourceEvent>) {
        let (events_tx, events_rx) = mpsc::channel();
        (
            Arc::new(Self {
                sinks: Mutex::new(Vec::new()),
                events_tx,
            }),
            events_rx,
        )
    }

    /// sink を登録一覧へ追加し、登録イベントを送る。
    fn add_sink(&self, sink: AudioTrackSinkPtr) {
        let mut sinks = self.sinks.lock().expect("sink 一覧のロックに失敗しました");
        sinks.push(sink);
        let _ = self.events_tx.send(AudioSourceEvent::AddSink(sink));
    }

    /// sink を登録一覧から削除し、解除イベントを送る。
    fn remove_sink(&self, sink: AudioTrackSinkPtr) {
        let mut sinks = self.sinks.lock().expect("sink 一覧のロックに失敗しました");
        sinks.retain(|registered| *registered != sink);
        let _ = self.events_tx.send(AudioSourceEvent::RemoveSink(sink));
    }

    /// 登録中の全 sink へ 48 kHz モノラル 16 bit PCM を送出する。
    ///
    /// `audio_data` は 16 bit PCM のバイト列であり、1 チャンネルあたりのフレーム数は
    /// バイト長の半分になる。
    fn send_pcm(&self, audio_data: &[u8]) {
        let sinks = self.sinks.lock().expect("sink 一覧のロックに失敗しました");
        let packet_infos = RtpPacketInfos::new(Vec::new());
        for sink in sinks.iter() {
            // Safety: 一覧に登録されている sink だけを呼び、remove_sink と
            // 同じロックで排他しているため、呼び出し中に sink が破棄されない。
            unsafe {
                sink.on_data(
                    audio_data,
                    16,
                    48_000,
                    1,
                    audio_data.len() / 2,
                    None,
                    packet_infos.as_ref(),
                );
            }
        }
    }
}

/// state と remote を固定値で返すテスト用音声ソースハンドラ。
struct FixedTestAudioSourceHandler {
    /// sink 一覧とイベント送信先を共有する状態。
    shared: Arc<TestAudioSourceShared>,
    /// state が返す値。
    state: MediaSourceState,
    /// remote が返す値。
    remote: bool,
    /// remove_sink の開始を通知するチャネル。通知しない場合は `None`。
    removal_started_tx: Option<mpsc::Sender<()>>,
}

impl AudioTrackSourceHandler for FixedTestAudioSourceHandler {
    fn state(&self) -> MediaSourceState {
        self.state
    }

    fn remote(&self) -> bool {
        self.remote
    }

    fn add_sink(&self, sink: AudioTrackSinkPtr) {
        self.shared.add_sink(sink);
    }

    fn remove_sink(&self, sink: AudioTrackSinkPtr) {
        if let Some(tx) = &self.removal_started_tx {
            let _ = tx.send(());
        }
        self.shared.remove_sink(sink);
    }
}

/// state を `Live`、remote を `false` として返すテスト用音声ソースを生成する。
fn create_test_audio_source() -> (
    AudioTrackSource,
    Arc<TestAudioSourceShared>,
    mpsc::Receiver<AudioSourceEvent>,
) {
    create_fixed_test_audio_source(MediaSourceState::Live, false, None)
}

/// state と remote を固定値で返すテスト用音声ソースを生成する。
fn create_fixed_test_audio_source(
    state: MediaSourceState,
    remote: bool,
    removal_started_tx: Option<mpsc::Sender<()>>,
) -> (
    AudioTrackSource,
    Arc<TestAudioSourceShared>,
    mpsc::Receiver<AudioSourceEvent>,
) {
    let (shared, events_rx) = TestAudioSourceShared::new();
    let source = AudioTrackSource::new_with_handler(Box::new(FixedTestAudioSourceHandler {
        shared: Arc::clone(&shared),
        state,
        remote,
        removal_started_tx,
    }));
    (source, shared, events_rx)
}

/// テスト用の AudioTrackSinkHandler が受け取った PCM の観測結果。
#[derive(Debug)]
struct ReceivedPcm {
    /// 受け取った PCM データ。
    data: Vec<u8>,
    /// 1 サンプルあたりのビット数。
    bits_per_sample: i32,
    /// サンプリングレート (Hz)。
    sample_rate: i32,
    /// チャンネル数。
    number_of_channels: usize,
    /// 1 チャンネルあたりのフレーム数。
    number_of_frames: usize,
    /// absolute capture timestamp (ミリ秒)。
    absolute_capture_timestamp_ms: Option<i64>,
    /// RtpPacketInfos が空だったかどうか。
    packet_infos_empty: bool,
}

/// 受け取った PCM をチャネルへ送る AudioTrackSinkHandler。
struct RecordingPcmSinkHandler {
    /// 受け取った PCM の送り先。
    tx: mpsc::Sender<ReceivedPcm>,
}

impl AudioTrackSinkHandler for RecordingPcmSinkHandler {
    fn on_data(
        &mut self,
        audio_data: &[u8],
        bits_per_sample: i32,
        sample_rate: i32,
        number_of_channels: usize,
        number_of_frames: usize,
        absolute_capture_timestamp_ms: Option<i64>,
        packet_infos: RtpPacketInfosRef<'_>,
    ) {
        self.tx
            .send(ReceivedPcm {
                data: audio_data.to_vec(),
                bits_per_sample,
                sample_rate,
                number_of_channels,
                number_of_frames,
                absolute_capture_timestamp_ms,
                packet_infos_empty: packet_infos.is_empty(),
            })
            .expect("受け取った PCM の送信に失敗しました");
    }
}

/// 受け取った PCM を記録する AudioTrackSink を生成する。
fn create_recording_audio_sink() -> (AudioTrackSink, mpsc::Receiver<ReceivedPcm>) {
    let (tx, rx) = mpsc::channel();
    let sink = AudioTrackSink::new_with_handler(Box::new(RecordingPcmSinkHandler { tx }));
    (sink, rx)
}

/// on_data の開始を通知し、解放されるまで待つ AudioTrackSinkHandler。
struct BlockingPcmSinkHandler {
    /// on_data を開始したことを知らせるチャネル。
    started_tx: mpsc::Sender<()>,
    /// on_data を完了させるための解放待ちチャネル。
    release_rx: mpsc::Receiver<()>,
    /// on_data が完了した後に受け取った PCM を送るチャネル。
    data_tx: mpsc::Sender<Vec<u8>>,
}

impl AudioTrackSinkHandler for BlockingPcmSinkHandler {
    fn on_data(
        &mut self,
        audio_data: &[u8],
        _bits_per_sample: i32,
        _sample_rate: i32,
        _number_of_channels: usize,
        _number_of_frames: usize,
        _absolute_capture_timestamp_ms: Option<i64>,
        _packet_infos: RtpPacketInfosRef<'_>,
    ) {
        self.started_tx
            .send(())
            .expect("on_data の開始通知に失敗しました");
        self.release_rx
            .recv()
            .expect("on_data の解放待ちに失敗しました");
        self.data_tx
            .send(audio_data.to_vec())
            .expect("受け取った PCM の送信に失敗しました");
    }
}

/// 送信側で音声フレームが生成されたことをテストへ通知するハンドラ。
struct SenderFrameNotifyHandler {
    /// フレームを観測したことの通知先。
    frame_tx: mpsc::Sender<()>,
}

impl FrameTransformerHandler for SenderFrameNotifyHandler {
    fn transform(&self, frame: TransformableFrame, delivery: TransformedFrameDelivery) {
        let _ = self.frame_tx.send(());
        delivery.send(frame);
    }
}

#[test]
fn audio_track_source_handler_reports_state_and_remote() {
    let (source, _shared, _events_rx) =
        create_fixed_test_audio_source(MediaSourceState::Muted, true, None);

    // ハンドラが返した state と remote がそのまま観測される。
    assert_eq!(
        source.state(),
        MediaSourceState::Muted,
        "ハンドラが返した Muted が state() で観測されません"
    );
    assert!(
        source.remote(),
        "ハンドラが返した true が remote() で観測されません"
    );
}

#[test]
fn audio_track_source_custom_source_sends_to_registered_sink() {
    let audio_factory = create_audio_test_factory();
    let (source, shared, _events_rx) = create_test_audio_source();
    let track = audio_factory
        .factory
        .create_audio_track(&source, "custom-audio-track")
        .expect("AudioTrack の生成に失敗しました");
    let (sink, rx) = create_recording_audio_sink();

    // 48 kHz モノラル 16 bit PCM の 10 ms 分 (480 フレーム、960 バイト) を生成する。
    let pcm: Vec<u8> = (0..480)
        .flat_map(|i| ((i as i16) * 10 - 2400).to_le_bytes())
        .collect();
    assert_eq!(
        pcm.len(),
        960,
        "10 ms 分の PCM の長さが 960 バイトではありません"
    );

    // sink を登録していない状態では、データを送出しても受信されない。
    shared.send_pcm(&pcm);
    assert!(
        rx.try_recv().is_err(),
        "sink を登録していない状態で PCM が受信されました"
    );

    // sink を登録すると、送出した 10 ms 分の PCM がそのまま届く。
    track.add_sink(&sink);
    shared.send_pcm(&pcm);
    let received = rx
        .recv_timeout(Duration::from_secs(5))
        .expect("登録した sink へ PCM が届きませんでした");
    assert_eq!(
        received.data, pcm,
        "送出した PCM と受信した PCM が一致しません"
    );
    assert_eq!(
        received.bits_per_sample, 16,
        "bits_per_sample が 16 ではありません"
    );
    assert_eq!(
        received.sample_rate, 48_000,
        "sample_rate が 48000 ではありません"
    );
    assert_eq!(
        received.number_of_channels, 1,
        "number_of_channels が 1 ではありません"
    );
    assert_eq!(
        received.number_of_frames, 480,
        "number_of_frames が 480 ではありません"
    );
    assert_eq!(
        received.absolute_capture_timestamp_ms, None,
        "指定していない absolute capture timestamp が None ではありません"
    );
    assert!(
        received.packet_infos_empty,
        "送出した RtpPacketInfos が空として受信されませんでした"
    );

    // 登録を解除した後は、データを送出しても受信されない。
    track.remove_sink(&sink);
    shared.send_pcm(&pcm);
    assert!(
        rx.try_recv().is_err(),
        "remove_sink の後にも sink へ PCM が届いています"
    );
}

#[test]
fn audio_track_source_notifies_add_sink_and_remove_sink() {
    let audio_factory = create_audio_test_factory();
    let (source, _shared, events_rx) = create_test_audio_source();
    let track = audio_factory
        .factory
        .create_audio_track(&source, "audio-source-events")
        .expect("AudioTrack の生成に失敗しました");
    let (sink, _rx) = create_recording_audio_sink();
    let expected_sink = AudioTrackSinkPtr::from_raw(
        NonNull::new(sink.as_ptr()).expect("AudioTrackSink のポインタが null でした"),
    );

    // AudioTrack::add_sink が独自ソースの AddSink に通知される。
    track.add_sink(&sink);
    let event = events_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("AddSink が通知されませんでした");
    match event {
        AudioSourceEvent::AddSink(sink_ptr) => assert_eq!(
            sink_ptr, expected_sink,
            "AddSink で通知された sink が登録した sink と一致しません"
        ),
        AudioSourceEvent::RemoveSink(_) => panic!("AddSink の代わりに RemoveSink が通知されました"),
    }

    // AudioTrack::remove_sink が独自ソースの RemoveSink に通知される。
    track.remove_sink(&sink);
    let event = events_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("RemoveSink が通知されませんでした");
    match event {
        AudioSourceEvent::RemoveSink(sink_ptr) => assert_eq!(
            sink_ptr, expected_sink,
            "RemoveSink で通知された sink が解除した sink と一致しません"
        ),
        AudioSourceEvent::AddSink(_) => panic!("RemoveSink の代わりに AddSink が通知されました"),
    }
}

#[test]
fn audio_track_source_multiple_sinks_receive_independently() {
    let audio_factory = create_audio_test_factory();
    let (source, shared, _events_rx) = create_test_audio_source();
    let track = audio_factory
        .factory
        .create_audio_track(&source, "audio-source-two-sinks")
        .expect("AudioTrack の生成に失敗しました");
    let (sink1, rx1) = create_recording_audio_sink();
    let (sink2, rx2) = create_recording_audio_sink();
    let pcm: Vec<u8> = (0..480)
        .flat_map(|i| ((i as i16) * 10 - 2400).to_le_bytes())
        .collect();

    // 2 つの sink を登録すると、両方へ同じ PCM が届く。
    track.add_sink(&sink1);
    track.add_sink(&sink2);
    shared.send_pcm(&pcm);
    let received1 = rx1
        .recv_timeout(Duration::from_secs(5))
        .expect("1 つ目の sink へ PCM が届きませんでした");
    let received2 = rx2
        .recv_timeout(Duration::from_secs(5))
        .expect("2 つ目の sink へ PCM が届きませんでした");
    assert_eq!(received1.data, pcm, "1 つ目の sink の PCM が一致しません");
    assert_eq!(received2.data, pcm, "2 つ目の sink の PCM が一致しません");

    // 片方だけ登録を解除すると、残った sink だけに PCM が届く。
    track.remove_sink(&sink1);
    shared.send_pcm(&pcm);
    let received2 = rx2
        .recv_timeout(Duration::from_secs(5))
        .expect("登録を残した sink へ PCM が届きませんでした");
    assert_eq!(received2.data, pcm, "残した sink の PCM が一致しません");
    assert!(
        rx1.try_recv().is_err(),
        "remove_sink した sink へ PCM が届いています"
    );
}

#[test]
fn audio_track_source_multiple_tracks_are_independent() {
    let audio_factory = create_audio_test_factory();
    let (source1, shared1, _events_rx1) = create_test_audio_source();
    let (source2, shared2, _events_rx2) = create_test_audio_source();
    let track1 = audio_factory
        .factory
        .create_audio_track(&source1, "audio-source-independent-1")
        .expect("1 つ目の AudioTrack の生成に失敗しました");
    let track2 = audio_factory
        .factory
        .create_audio_track(&source2, "audio-source-independent-2")
        .expect("2 つ目の AudioTrack の生成に失敗しました");
    let (sink1, rx1) = create_recording_audio_sink();
    let (sink2, rx2) = create_recording_audio_sink();
    let pcm: Vec<u8> = (0..480)
        .flat_map(|i| ((i as i16) * 10 - 2400).to_le_bytes())
        .collect();

    track1.add_sink(&sink1);
    track2.add_sink(&sink2);

    // 1 つ目のソースから送った PCM は、1 つ目の sink にだけ届く。
    shared1.send_pcm(&pcm);
    let received1 = rx1
        .recv_timeout(Duration::from_secs(5))
        .expect("1 つ目の sink へ PCM が届きませんでした");
    assert_eq!(received1.data, pcm, "1 つ目の sink の PCM が一致しません");
    assert!(
        rx2.try_recv().is_err(),
        "1 つ目のソースから送った PCM が 2 つ目の sink へ届いています"
    );

    // 2 つ目のソースから送った PCM は、2 つ目の sink にだけ届く。
    shared2.send_pcm(&pcm);
    let received2 = rx2
        .recv_timeout(Duration::from_secs(5))
        .expect("2 つ目の sink へ PCM が届きませんでした");
    assert_eq!(received2.data, pcm, "2 つ目の sink の PCM が一致しません");
    assert!(
        rx1.try_recv().is_err(),
        "2 つ目のソースから送った PCM が 1 つ目の sink へ届いています"
    );
}

#[test]
fn audio_track_source_remove_sink_waits_for_on_data() {
    let audio_factory = create_audio_test_factory();
    let (removal_started_tx, removal_started_rx) = mpsc::channel();
    let (source, shared, events_rx) =
        create_fixed_test_audio_source(MediaSourceState::Live, false, Some(removal_started_tx));
    let track = audio_factory
        .factory
        .create_audio_track(&source, "audio-source-remove-wait")
        .expect("AudioTrack の生成に失敗しました");
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let (data_tx, data_rx) = mpsc::channel();
    let sink = AudioTrackSink::new_with_handler(Box::new(BlockingPcmSinkHandler {
        started_tx,
        release_rx,
        data_tx,
    }));
    let pcm: Vec<u8> = (0..480)
        .flat_map(|i| ((i as i16) * 10 - 2400).to_le_bytes())
        .collect();

    track.add_sink(&sink);
    let event = events_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("AddSink が通知されませんでした");
    assert!(
        matches!(event, AudioSourceEvent::AddSink(_)),
        "AddSink が通知されませんでした"
    );

    // 別スレッドで PCM を送出し、on_data の実行中に止める。
    let shared_for_send = Arc::clone(&shared);
    let pcm_for_send = pcm.clone();
    let send_handle = std::thread::spawn(move || {
        shared_for_send.send_pcm(&pcm_for_send);
    });
    started_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("on_data が開始されませんでした");

    // on_data が実行中のまま、別スレッドから AudioTrack::remove_sink を呼ぶ。
    let (remove_done_tx, remove_done_rx) = mpsc::channel();
    let track_for_remove = track.clone();
    let remove_handle = std::thread::spawn(move || {
        track_for_remove.remove_sink(&sink);
        remove_done_tx
            .send(())
            .expect("remove_sink の完了通知に失敗しました");
        // sink の所有者は remove_sink が返った後に sink を破棄する。
        drop(sink);
    });
    removal_started_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("remove_sink が開始されませんでした");

    // on_data が完了していない間は remove_sink が返らない。
    assert!(
        remove_done_rx.try_recv().is_err(),
        "on_data の実行中に remove_sink が返っています"
    );

    // on_data を完了させると remove_sink も完了する。
    release_tx
        .send(())
        .expect("on_data の解放通知に失敗しました");
    send_handle
        .join()
        .expect("PCM 送出スレッドの join に失敗しました");
    remove_handle
        .join()
        .expect("remove_sink スレッドの join に失敗しました");
    let received = data_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("on_data で受け取った PCM を取得できませんでした");
    assert_eq!(received, pcm, "on_data で受け取った PCM が一致しません");
    remove_done_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("remove_sink の完了通知を受け取れませんでした");
    let event = events_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("RemoveSink が通知されませんでした");
    assert!(
        matches!(event, AudioSourceEvent::RemoveSink(_)),
        "RemoveSink が通知されませんでした"
    );
}

#[test]
fn audio_track_source_used_by_audio_rtp_sender() {
    // Windows では libwebrtc の WinsockInitializer で Winsock を初期化する。
    let _winsock = initialize_winsock();

    with_connected_audio_peers_and_factory(AudioInput::Dummy, |factory, sender, _receiver| {
        // 独自ソースと音声トラックを生成する。
        let (source, shared, events_rx) = create_test_audio_source();
        let track = factory
            .create_audio_track(&source, "custom-source-sender")
            .expect("AudioTrack の生成に失敗しました");
        let stream_track = track.cast_to_media_stream_track();

        // 既存のトラックを外して独自ソースのトラックを送信側に設定する。
        assert!(sender.set_track(None), "既存のトラックの解除に失敗しました");
        assert!(
            sender.set_track(Some(&stream_track)),
            "独自ソースのトラックの設定に失敗しました"
        );
        let event = events_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("送信側からの AddSink が通知されませんでした");
        let sender_sink = match event {
            AudioSourceEvent::AddSink(sink) => sink,
            AudioSourceEvent::RemoveSink(_) => {
                panic!("送信側の AddSink の代わりに RemoveSink が通知されました")
            }
        };

        // 送信側で音声フレームが生成されたことを観測するハンドラを設定する。
        let (frame_tx, frame_rx) = mpsc::channel();
        let transformer =
            FrameTransformer::new_with_handler(Box::new(SenderFrameNotifyHandler { frame_tx }));
        sender.set_frame_transformer(transformer);

        // 48 kHz モノラル 16 bit PCM の 10 ms 分を 440 Hz のサイン波として注入する。
        let mut pcm = vec![0u8; 960];
        for (i, chunk) in pcm.chunks_exact_mut(2).enumerate() {
            let angle = (i as f64) * 440.0 * std::f64::consts::TAU / 48_000.0;
            let sample = (angle.sin() * 3000.0) as i16;
            chunk.copy_from_slice(&sample.to_le_bytes());
        }

        // 独自ソースへ 10 ms ごとに PCM を注入し、送信側で音声フレームが観測されるまで待つ。
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut observed = false;
        while Instant::now() < deadline {
            shared.send_pcm(&pcm);
            if frame_rx.try_recv().is_ok() {
                observed = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            observed,
            "PCM 注入後に送信側で音声フレームを観測できませんでした"
        );

        // トラックを外すと、送信側からの RemoveSink が通知される。
        assert!(sender.set_track(None), "トラックの解除に失敗しました");
        let event = events_rx
            .recv_timeout(Duration::from_secs(5))
            .expect("送信側からの RemoveSink が通知されませんでした");
        match event {
            AudioSourceEvent::RemoveSink(sink) => assert_eq!(
                sink, sender_sink,
                "RemoveSink で通知された sink が AddSink の sink と一致しません"
            ),
            AudioSourceEvent::AddSink(_) => {
                panic!("送信側の RemoveSink の代わりに AddSink が通知されました")
            }
        }
    });
}

#[test]
fn frame_transformer_create_and_drop() {
    struct TransformHandler;

    impl FrameTransformerHandler for TransformHandler {
        fn transform(&self, frame: TransformableFrame, delivery: TransformedFrameDelivery) {
            delivery.send(frame);
        }
    }

    let transformer = FrameTransformer::new_with_handler(Box::new(TransformHandler));
    drop(transformer);
}

#[test]
fn frame_transformer_accepts_send_only_handler() {
    /// `Cell` を持ち `Sync` でないハンドラ。
    struct SendOnlyHandler {
        /// `transform` が呼ばれた回数を保持する。
        count: Cell<u32>,
    }

    impl FrameTransformerHandler for SendOnlyHandler {
        fn transform(&self, frame: TransformableFrame, delivery: TransformedFrameDelivery) {
            // `Cell` は `Sync` でないため、このハンドラは `Send` のみを満たす。
            self.count.set(self.count.get() + 1);
            delivery.send(frame);
        }
    }

    // `FrameTransformerHandler` は `Sync` を要求しないため、
    // `Sync` でないハンドラをそのまま渡せる。
    let _transformer = FrameTransformer::new_with_handler(Box::new(SendOnlyHandler {
        count: Cell::new(0),
    }));
}

#[test]
fn transformable_frame_direction_from_raw() {
    // C 側が公開する Direction の定数と Rust 側の変換が一致していることを確認する。
    assert_eq!(
        TransformableFrameDirection::from_raw(unsafe {
            ffi::webrtc_TransformableFrameInterface_Direction_kUnknown
        }),
        TransformableFrameDirection::Unknown,
        "kUnknown が Unknown に変換されていません"
    );
    assert_eq!(
        TransformableFrameDirection::from_raw(unsafe {
            ffi::webrtc_TransformableFrameInterface_Direction_kReceiver
        }),
        TransformableFrameDirection::Receiver,
        "kReceiver が Receiver に変換されていません"
    );
    assert_eq!(
        TransformableFrameDirection::from_raw(unsafe {
            ffi::webrtc_TransformableFrameInterface_Direction_kSender
        }),
        TransformableFrameDirection::Sender,
        "kSender が Sender に変換されていません"
    );

    // 定義されていない値は Other として保持され、そのまま戻る。
    assert_eq!(
        TransformableFrameDirection::from_raw(999),
        TransformableFrameDirection::Other(999),
        "定義されていない値が Other として保持されていません"
    );
    assert_eq!(
        TransformableFrameDirection::Other(999).to_raw(),
        999,
        "Other が保持する値がそのまま返っていません"
    );
}

#[test]
fn audio_frame_type_from_raw() {
    // C 側が公開する FrameType の定数と Rust 側の変換が一致していることを確認する。
    assert_eq!(
        TransformableAudioFrameType::from_raw(unsafe {
            ffi::webrtc_TransformableAudioFrameInterface_FrameType_kEmptyFrame
        }),
        TransformableAudioFrameType::Empty,
        "kEmptyFrame が Empty に変換されていません"
    );
    assert_eq!(
        TransformableAudioFrameType::from_raw(unsafe {
            ffi::webrtc_TransformableAudioFrameInterface_FrameType_kAudioFrameSpeech
        }),
        TransformableAudioFrameType::Speech,
        "kAudioFrameSpeech が Speech に変換されていません"
    );
    assert_eq!(
        TransformableAudioFrameType::from_raw(unsafe {
            ffi::webrtc_TransformableAudioFrameInterface_FrameType_kAudioFrameCN
        }),
        TransformableAudioFrameType::ComfortNoise,
        "kAudioFrameCN が ComfortNoise に変換されていません"
    );

    // 未知の値は Unknown として保持され、そのまま戻る。
    assert_eq!(
        TransformableAudioFrameType::from_raw(999),
        TransformableAudioFrameType::Unknown(999),
        "未知の値が Unknown として保持されていません"
    );
    assert_eq!(
        TransformableAudioFrameType::Unknown(999).to_raw(),
        999,
        "Unknown が保持する値がそのまま返っていません"
    );
}

#[test]
fn audio_frame_transformer_receives_audio_frames() {
    // Windows では libwebrtc の WinsockInitializer で Winsock を初期化する。
    let _winsock = initialize_winsock();

    // ローカルの 2 つの PeerConnection を接続し、音声トラックに FrameTransformer を設定して、
    // 送信側と受信側の両方で音声フレームを受け取れることを確認する。
    //
    // 音声は ADM のハンドラで 48 kHz モノラルの PCM を 10 ms ごとに注入して生成する。
    // libwebrtc は録音した PCM をエンコーダーへ流すため、実デバイスが無くても音声送信経路が動く。
    // 送信側は audio level を書き換えてから送り、受信側でその値が観測できることまで確認する。

    /// 変換ハンドラが観測した音声フレームの情報。
    ///
    /// フレームは libwebrtc のスレッド上で処理されるため、情報をコピーしてテスト本体へ渡す。
    #[derive(Debug)]
    struct AudioFrameObservation {
        /// フレームの SSRC。
        ssrc: u32,
        /// フレームの MIME type。取得できなかった場合はエラー。
        mime_type: Result<String>,
        /// フレームの方向。
        direction: TransformableFrameDirection,
        /// フレームの種別。
        frame_type: TransformableAudioFrameType,
        /// シーケンス番号。
        sequence_number: Option<u16>,
        /// absolute capture timestamp (ミリ秒)。
        absolute_capture_timestamp: Option<u64>,
        /// audio level (dBov)。
        audio_level: Option<u8>,
        /// audio level を変更できるかどうか。
        can_set_audio_level: bool,
        /// 寄与ソース (CSRC) の一覧。
        contributing_sources: Vec<u32>,
    }

    /// 音声フレームの情報をチャネルへ送る変換ハンドラ。
    struct AudioFrameTransformHandler {
        /// 観測した情報の送り先。
        observations: mpsc::Sender<AudioFrameObservation>,
        /// 書き換える audio level。書き換えない側は `None`。
        rewrite_audio_level: Option<u8>,
    }

    impl FrameTransformerHandler for AudioFrameTransformHandler {
        fn transform(&self, frame: TransformableFrame, delivery: TransformedFrameDelivery) {
            // 音声フレームとして扱えないフレームは変換せずにそのまま流す。
            let mut frame = match TransformableAudioFrame::try_from(frame) {
                Ok(frame) => frame,
                Err(frame) => {
                    delivery.send(frame);
                    return;
                }
            };
            let observation = AudioFrameObservation {
                ssrc: frame.ssrc(),
                mime_type: frame.mime_type(),
                direction: frame.direction(),
                frame_type: frame.frame_type(),
                sequence_number: frame.sequence_number(),
                absolute_capture_timestamp: frame.absolute_capture_timestamp(),
                audio_level: frame.audio_level(),
                can_set_audio_level: frame.can_set_audio_level(),
                contributing_sources: frame.contributing_sources().to_vec(),
            };
            // テスト本体が観測結果を受け取らずに終了した場合も、変換は続ける。
            let _ = self.observations.send(observation);
            // 書き換えた audio level は、変換後のフレームとして送信・受信される。
            if let Some(audio_level) = self.rewrite_audio_level
                && frame.can_set_audio_level()
            {
                frame.set_audio_level(Some(audio_level));
            }
            delivery.send(frame.into_base());
        }
    }

    /// 観測結果を最大 `max` 件集める。1 件も届かない場合はタイムアウトで打ち切る。
    fn collect_observations(
        rx: &mpsc::Receiver<AudioFrameObservation>,
        max: usize,
    ) -> Vec<AudioFrameObservation> {
        let mut observations = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(30);
        while observations.len() < max {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            match rx.recv_timeout(remaining) {
                Ok(observation) => observations.push(observation),
                Err(_) => break,
            }
        }
        observations
    }

    with_connected_audio_peers_and_factory(AudioInput::Pcm, |_factory, sender, receiver| {
        // 音声フレームの観測結果をテスト本体へ渡すチャネル。
        let (sender_observations_tx, sender_observations_rx) =
            mpsc::channel::<AudioFrameObservation>();
        let (receiver_observations_tx, receiver_observations_rx) =
            mpsc::channel::<AudioFrameObservation>();
        let sender_transformer =
            FrameTransformer::new_with_handler(Box::new(AudioFrameTransformHandler {
                observations: sender_observations_tx,
                // 送信側で audio level を書き換え、受信側で同じ値が観測できることを確認する。
                rewrite_audio_level: Some(10),
            }));
        let receiver_transformer =
            FrameTransformer::new_with_handler(Box::new(AudioFrameTransformHandler {
                observations: receiver_observations_tx,
                rewrite_audio_level: None,
            }));

        // ネゴシエーションで決まった送信側の SSRC を取得する。受信側も同じ SSRC になる。
        let parameters = sender.get_parameters();
        let encodings = parameters.encodings();
        let sender_ssrc = encodings
            .get(0)
            .and_then(|encoding| encoding.ssrc())
            .expect("送信側の SSRC が決まっていません");

        // ネゴシエーションが完了してからフレーム変換を設定する。送受信の全フレームが対象になる。
        sender.set_frame_transformer(sender_transformer);
        receiver.set_frame_transformer(receiver_transformer);

        // 送信側の観測結果を確認する。
        let sender_observations = collect_observations(&sender_observations_rx, 10);
        assert!(
            !sender_observations.is_empty(),
            "送信側で音声フレームを 1 件も受け取れませんでした"
        );
        for observation in &sender_observations {
            assert_eq!(
                observation.direction,
                TransformableFrameDirection::Sender,
                "送信側のフレームの方向が Sender ではありません"
            );
            assert_eq!(
                observation.ssrc, sender_ssrc,
                "送信側のフレームの SSRC が送信側の SSRC と一致しません"
            );
            let mime_type = observation
                .mime_type
                .as_ref()
                .expect("送信側のフレームの MIME type を取得できませんでした");
            assert!(
                mime_type.starts_with("audio/"),
                "送信側のフレームの MIME type が audio/ で始まっていません: {}",
                mime_type
            );
            assert!(
                observation.can_set_audio_level,
                "送信側のフレームで audio level を変更できないと報告されました"
            );
            assert!(
                observation.contributing_sources.is_empty(),
                "送信側のフレームに想定外の CSRC が含まれています: {:?}",
                observation.contributing_sources
            );
        }
        assert!(
            sender_observations
                .iter()
                .any(|observation| observation.frame_type == TransformableAudioFrameType::Speech),
            "送信側で音声フレーム (Speech) を観測できませんでした: {:?}",
            sender_observations
        );
        assert!(
            sender_observations
                .iter()
                .any(|observation| observation.audio_level.is_some()),
            "送信側で audio level を取得できませんでした: {:?}",
            sender_observations
        );
        assert!(
            sender_observations
                .iter()
                .any(|observation| observation.absolute_capture_timestamp.is_some()),
            "送信側で absolute capture timestamp を取得できませんでした: {:?}",
            sender_observations
        );

        // 受信側の観測結果を確認する。
        let receiver_observations = collect_observations(&receiver_observations_rx, 10);
        assert!(
            !receiver_observations.is_empty(),
            "受信側で音声フレームを 1 件も受け取れませんでした"
        );
        for observation in &receiver_observations {
            assert_eq!(
                observation.direction,
                TransformableFrameDirection::Receiver,
                "受信側のフレームの方向が Receiver ではありません"
            );
            assert_eq!(
                observation.ssrc, sender_ssrc,
                "受信側のフレームの SSRC が送信側の SSRC と一致しません"
            );
            assert!(
                observation.sequence_number.is_some(),
                "受信側のフレームでシーケンス番号を取得できませんでした"
            );
            let mime_type = observation
                .mime_type
                .as_ref()
                .expect("受信側のフレームの MIME type を取得できませんでした");
            assert!(
                mime_type.starts_with("audio/"),
                "受信側のフレームの MIME type が audio/ で始まっていません: {}",
                mime_type
            );
            assert!(
                observation.can_set_audio_level,
                "受信側のフレームで audio level を変更できないと報告されました"
            );
        }
        assert!(
            receiver_observations
                .iter()
                .any(|observation| observation.frame_type == TransformableAudioFrameType::Speech),
            "受信側で音声フレーム (Speech) を観測できませんでした: {:?}",
            receiver_observations
        );
        // 送信側で書き換えた audio level が、受信側のフレームで観測できることを確認する。
        assert!(
            receiver_observations
                .iter()
                .any(|observation| observation.audio_level == Some(10)),
            "送信側で書き換えた audio level が受信側で観測できませんでした: {:?}",
            receiver_observations
        );
    });
}

#[test]
fn frame_transformer_delivers_transformed_frame_asynchronously() {
    // 変換後フレームを transform から戻った後に別スレッドから配送できることを確認する。
    //
    // 送信側のハンドラがフレームと配送ハンドルをワーカースレッドへ移し、ワーカーが
    // 配送ハンドルで配送する。配送されたフレームが受信側の変換ハンドラへ届くことで、
    // 配送ハンドルから実際に配送できたことを確認する。
    let _winsock = initialize_winsock();

    // 配送用ワーカースレッドへ送る指示。
    enum DeliveryCommand {
        Deliver {
            frame: TransformableFrame,
            delivery: TransformedFrameDelivery,
        },
        Shutdown,
    }

    // 変換後フレームを別スレッドで配送する送信側ハンドラ。
    //
    // FrameTransformerHandler は Send のみを要求し、transform は &self で呼ばれる。
    // 状態を配送用ワーカースレッドに所有させ、mpsc チャネルで指示を送る。
    struct AsyncTransformHandler {
        command_tx: mpsc::Sender<DeliveryCommand>,
        transform_count: Arc<AtomicUsize>,
        // テストから start_short_circuiting / stop_short_circuiting を呼べるよう、
        // transform に渡された配送ハンドルの複製をテストへ渡す。
        delivery_tx: mpsc::Sender<TransformedFrameDelivery>,
    }

    impl FrameTransformerHandler for AsyncTransformHandler {
        fn transform(&self, frame: TransformableFrame, delivery: TransformedFrameDelivery) {
            self.transform_count.fetch_add(1, Ordering::SeqCst);
            // transform から戻った後に別スレッドで配送するため、フレームと配送ハンドルを
            // ワーカースレッドへ移す。
            let _ = self.delivery_tx.send(delivery.clone());
            let _ = self
                .command_tx
                .send(DeliveryCommand::Deliver { frame, delivery });
        }
    }

    // 受信側でフレームの到着をテストへ通知するハンドラ。
    struct ObservingTransformHandler {
        frame_tx: mpsc::Sender<()>,
    }

    impl FrameTransformerHandler for ObservingTransformHandler {
        fn transform(&self, frame: TransformableFrame, delivery: TransformedFrameDelivery) {
            let _ = self.frame_tx.send(());
            delivery.send(frame);
        }
    }

    with_connected_audio_peers_and_factory(AudioInput::Pcm, |_factory, sender, receiver| {
        // TransformedFrameDelivery が Send + Sync + Clone であることを型で確認する。
        fn assert_send_sync_clone<T: Send + Sync + Clone>() {}
        assert_send_sync_clone::<TransformedFrameDelivery>();

        // 受信側に変換ハンドラを設定し、デパケタイザーとデコーダーの間でフレームを受け取る。
        let (receiver_frame_tx, receiver_frame_rx) = mpsc::channel::<()>();
        let receiver_transformer =
            FrameTransformer::new_with_handler(Box::new(ObservingTransformHandler {
                frame_tx: receiver_frame_tx,
            }));
        receiver.set_frame_transformer(receiver_transformer);

        // 送信側に、別スレッドから配送する変換ハンドラを設定する。
        let (delivery_tx, delivery_rx) = mpsc::channel::<TransformedFrameDelivery>();
        let (command_tx, command_rx) = mpsc::channel::<DeliveryCommand>();
        let sender_transform_count = Arc::new(AtomicUsize::new(0));
        let sender_delivery_count = Arc::new(AtomicUsize::new(0));
        let delivery_count_for_worker = Arc::clone(&sender_delivery_count);
        // 配送用ワーカースレッドが変換後フレームと配送ハンドルを受け取り、配送ハンドルで配送する。
        // transform は mpsc チャネルでこのスレッドへ指示を送る。
        let delivery_worker = std::thread::spawn(move || {
            while let Ok(command) = command_rx.recv() {
                match command {
                    DeliveryCommand::Deliver { frame, delivery } => {
                        delivery.send(frame);
                        delivery_count_for_worker.fetch_add(1, Ordering::SeqCst);
                    }
                    DeliveryCommand::Shutdown => break,
                }
            }
        });
        let sender_transformer =
            FrameTransformer::new_with_handler(Box::new(AsyncTransformHandler {
                command_tx: command_tx.clone(),
                transform_count: Arc::clone(&sender_transform_count),
                delivery_tx,
            }));
        sender.set_frame_transformer(sender_transformer);

        // 変換後フレームの配送ハンドルが transform に渡されたことを確認する。
        let delivery = delivery_rx
            .recv_timeout(Duration::from_secs(10))
            .expect("配送ハンドルが transform に渡されませんでした");

        // ハンドラが別スレッドから配送したフレームが受信側の変換ハンドラに届くことを
        // 確認する。受信側にフレームが届くこと自体が、配送ハンドルから実際に
        // 配送できた証拠になる。
        assert!(
            receiver_frame_rx
                .recv_timeout(Duration::from_secs(10))
                .is_ok(),
            "別スレッドから配送した変換後フレームが受信側のハンドラに届きませんでした"
        );
        assert!(
            sender_transform_count.load(Ordering::SeqCst) > 0,
            "送信側の transform が呼ばれていません"
        );
        // 受信側のフレーム到着と配送の記録は別スレッドで行われるため、
        // 記録が追い付くまで少し待つ。
        let delivery_deadline = std::time::Instant::now() + Duration::from_secs(5);
        while sender_delivery_count.load(Ordering::SeqCst) == 0
            && std::time::Instant::now() < delivery_deadline
        {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            sender_delivery_count.load(Ordering::SeqCst) > 0,
            "配送ハンドルからフレームを配送できませんでした"
        );

        // start_short_circuiting で transform が呼ばれなくなることを確認する。
        delivery.start_short_circuiting();
        // 呼び出し時点で変換中だったフレームが残っている可能性があるため、
        // 少し待ってから測定を始める。
        std::thread::sleep(Duration::from_millis(300));
        let count_before = sender_transform_count.load(Ordering::SeqCst);
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(
            sender_transform_count.load(Ordering::SeqCst),
            count_before,
            "start_short_circuiting の後も transform が呼ばれています"
        );

        // stop_short_circuiting で transform が再開することを確認する。
        delivery.stop_short_circuiting();
        let resume_deadline = std::time::Instant::now() + Duration::from_secs(10);
        while std::time::Instant::now() < resume_deadline
            && sender_transform_count.load(Ordering::SeqCst) == count_before
        {
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(
            sender_transform_count.load(Ordering::SeqCst) > count_before,
            "stop_short_circuiting の後に transform が再開しませんでした"
        );

        // 配送用ワーカースレッドを停止する。
        command_tx
            .send(DeliveryCommand::Shutdown)
            .expect("配送用ワーカースレッドへの停止指示の送信に失敗しました");
        delivery_worker
            .join()
            .expect("配送用ワーカースレッドの join に失敗しました");
    });
}

#[test]
fn video_frame_metadata_full_roundtrip() {
    let mut metadata = VideoFrameMetadata::new();

    metadata.set_rotation(VideoRotation::R90);
    assert_eq!(metadata.rotation(), VideoRotation::R90);
    metadata.set_content_type(VideoContentType::Unspecified);
    assert_eq!(metadata.content_type(), VideoContentType::Unspecified);
    metadata.set_content_type(VideoContentType::Screenshare);
    assert_eq!(metadata.content_type(), VideoContentType::Screenshare);
    metadata.set_csrcs(&[1, 2, 3]);
    assert_eq!(metadata.csrcs(), vec![1, 2, 3]);
    metadata.set_decode_target_indications(&[
        DecodeTargetIndication::NotPresent,
        DecodeTargetIndication::Discardable,
        DecodeTargetIndication::Switch,
        DecodeTargetIndication::Required,
    ]);
    assert_eq!(
        metadata.decode_target_indications(),
        vec![
            DecodeTargetIndication::NotPresent,
            DecodeTargetIndication::Discardable,
            DecodeTargetIndication::Switch,
            DecodeTargetIndication::Required,
        ]
    );

    let mut vp8 = RTPVideoHeaderVP8::new();
    vp8.set_picture_id(42);
    vp8.set_temporal_idx(1);
    metadata.set_rtp_video_header_codec_specifics(RTPVideoHeaderCodecSpecifics::VP8(vp8));
    match metadata.rtp_video_header_codec_specifics() {
        RTPVideoHeaderCodecSpecifics::VP8(v) => {
            assert_eq!(v.picture_id(), 42);
            assert_eq!(v.temporal_idx(), 1);
        }
        _ => panic!("RTPVideoHeaderCodecSpecifics::VP8 が返る想定でした"),
    }

    let mut vp9 = RTPVideoHeaderVP9::new();
    vp9.set_spatial_idx(2);
    vp9.set_num_spatial_layers(3);
    metadata.set_rtp_video_header_codec_specifics(RTPVideoHeaderCodecSpecifics::VP9(vp9));
    match metadata.rtp_video_header_codec_specifics() {
        RTPVideoHeaderCodecSpecifics::VP9(v) => {
            assert_eq!(v.spatial_idx(), 2);
            assert_eq!(v.num_spatial_layers(), 3);
        }
        _ => panic!("RTPVideoHeaderCodecSpecifics::VP9 が返る想定でした"),
    }

    let mut h264 = RTPVideoHeaderH264::new();
    h264.set_nalu_type(5);
    h264.set_packetization_type(H264PacketizationType::StapA);
    h264.set_packetization_mode(H264PacketizationMode::NonInterleaved);
    metadata.set_rtp_video_header_codec_specifics(RTPVideoHeaderCodecSpecifics::H264(h264));
    match metadata.rtp_video_header_codec_specifics() {
        RTPVideoHeaderCodecSpecifics::H264(v) => {
            assert_eq!(v.nalu_type(), 5);
            assert_eq!(v.packetization_type(), H264PacketizationType::StapA);
            assert_eq!(
                v.packetization_mode(),
                H264PacketizationMode::NonInterleaved
            );
        }
        _ => panic!("RTPVideoHeaderCodecSpecifics::H264 が返る想定でした"),
    }

    metadata.set_rtp_video_header_codec_specifics(RTPVideoHeaderCodecSpecifics::None);
    assert!(matches!(
        metadata.rtp_video_header_codec_specifics(),
        RTPVideoHeaderCodecSpecifics::None
    ));

    // Clone がディープコピーされ、元の値と一致することを確認する。
    metadata.set_width(640);
    let cloned = metadata.clone();
    assert_eq!(cloned.frame_type(), metadata.frame_type());
    assert_eq!(cloned.width(), metadata.width());
    assert_eq!(cloned.height(), metadata.height());
    assert_eq!(cloned.frame_id(), metadata.frame_id());
    assert_eq!(cloned.spatial_index(), metadata.spatial_index());
    assert_eq!(cloned.temporal_index(), metadata.temporal_index());
    assert_eq!(cloned.dependencies(), metadata.dependencies());
    assert_eq!(
        cloned.is_last_frame_in_picture(),
        metadata.is_last_frame_in_picture()
    );
    assert_eq!(cloned.simulcast_idx(), metadata.simulcast_idx());
    assert_eq!(cloned.codec(), metadata.codec());
    assert_eq!(cloned.ssrc(), metadata.ssrc());
    assert_eq!(cloned.rotation(), metadata.rotation());
    assert_eq!(cloned.content_type(), metadata.content_type());
    assert_eq!(
        cloned.decode_target_indications(),
        metadata.decode_target_indications()
    );
    assert_eq!(cloned.csrcs(), metadata.csrcs());
    // クローン後の書き換えが元に影響しないことを確認する。
    let mut cloned = cloned;
    cloned.set_width(999);
    assert_eq!(metadata.width(), 640);
    assert_eq!(cloned.width(), 999);
}

#[test]
fn video_frame_metadata_basic_fields_roundtrip() {
    let mut metadata = VideoFrameMetadata::new();

    metadata.set_frame_type(VideoFrameType::Key);
    assert_eq!(metadata.frame_type(), VideoFrameType::Key);
    metadata.set_width(640);
    metadata.set_height(480);
    assert_eq!(metadata.width(), 640);
    assert_eq!(metadata.height(), 480);
    metadata.set_frame_id(Some(42));
    assert_eq!(metadata.frame_id(), Some(42));
    metadata.set_frame_id(None);
    assert_eq!(metadata.frame_id(), None);
    metadata.set_spatial_index(1);
    metadata.set_temporal_index(2);
    assert_eq!(metadata.spatial_index(), 1);
    assert_eq!(metadata.temporal_index(), 2);
    metadata.set_dependencies(Some(&[10, 20, 30]));
    assert_eq!(metadata.dependencies(), Some(&[10, 20, 30][..]));
    metadata.set_dependencies(None);
    assert_eq!(metadata.dependencies(), None);
    metadata.set_is_last_frame_in_picture(true);
    assert!(metadata.is_last_frame_in_picture());
    metadata.set_simulcast_idx(3);
    assert_eq!(metadata.simulcast_idx(), 3);
    metadata.set_codec(VideoCodecType::Vp8);
    assert_eq!(metadata.codec(), VideoCodecType::Vp8);
    metadata.set_ssrc(12345);
    assert_eq!(metadata.ssrc(), 12345);
}

#[test]
fn rtp_video_header_vp8_full_roundtrip() {
    let mut header = RTPVideoHeaderVP8::new();
    header.set_non_reference(true);
    header.set_picture_id(1234);
    header.set_tl0_pic_idx(5);
    header.set_temporal_idx(2);
    header.set_layer_sync(true);
    header.set_key_idx(3);
    header.set_partition_id(7);
    header.set_beginning_of_partition(true);
    assert!(header.non_reference());
    assert_eq!(header.picture_id(), 1234);
    assert_eq!(header.tl0_pic_idx(), 5);
    assert_eq!(header.temporal_idx(), 2);
    assert!(header.layer_sync());
    assert_eq!(header.key_idx(), 3);
    assert_eq!(header.partition_id(), 7);
    assert!(header.beginning_of_partition());

    // Clone がディープコピーされ、元の値と一致することを確認する。
    let cloned = header.clone();
    assert_eq!(cloned.picture_id(), header.picture_id());
    assert_eq!(cloned.temporal_idx(), header.temporal_idx());
    assert_eq!(cloned.key_idx(), header.key_idx());
    assert_eq!(
        cloned.beginning_of_partition(),
        header.beginning_of_partition()
    );
}

#[test]
fn rtp_video_header_vp9_full_roundtrip() {
    let mut header = RTPVideoHeaderVP9::new();
    header.set_inter_pic_predicted(true);
    header.set_flexible_mode(true);
    header.set_beginning_of_frame(true);
    header.set_end_of_frame(true);
    header.set_ss_data_available(true);
    header.set_non_ref_for_inter_layer_pred(true);
    header.set_picture_id(4321);
    header.set_max_picture_id(8191);
    header.set_tl0_pic_idx(9);
    header.set_temporal_idx(3);
    header.set_spatial_idx(1);
    header.set_temporal_up_switch(true);
    header.set_inter_layer_predicted(true);
    header.set_gof_idx(2);
    header.set_num_ref_pics(2);
    header.set_pid_diff(0, 1);
    header.set_pid_diff(1, 2);
    header.set_ref_picture_id(0, 100);
    header.set_ref_picture_id(1, 200);
    header.set_num_spatial_layers(3);
    header.set_first_active_layer(1);
    header.set_spatial_layer_resolution_present(true);
    header.set_width(0, 640);
    header.set_width(1, 1280);
    header.set_height(0, 480);
    header.set_height(1, 720);
    header.set_end_of_picture(true);

    let mut gof = GofInfoVP9::new();
    gof.set_num_frames_in_gof(2);
    gof.set_temporal_idx(0, 0);
    gof.set_temporal_idx(1, 1);
    gof.set_temporal_up_switch(0, true);
    gof.set_num_ref_pics(0, 1);
    gof.set_pid_diff(0, 0, 2);
    gof.set_pid_start(10);
    header.set_gof(&gof);

    assert!(header.inter_pic_predicted());
    assert!(header.flexible_mode());
    assert!(header.beginning_of_frame());
    assert!(header.end_of_frame());
    assert!(header.ss_data_available());
    assert!(header.non_ref_for_inter_layer_pred());
    assert_eq!(header.picture_id(), 4321);
    assert_eq!(header.max_picture_id(), 8191);
    assert_eq!(header.tl0_pic_idx(), 9);
    assert_eq!(header.temporal_idx(), 3);
    assert_eq!(header.spatial_idx(), 1);
    assert!(header.temporal_up_switch());
    assert!(header.inter_layer_predicted());
    assert_eq!(header.gof_idx(), 2);
    assert_eq!(header.num_ref_pics(), 2);
    assert_eq!(header.pid_diff(0), Some(1));
    assert_eq!(header.pid_diff(1), Some(2));
    assert_eq!(header.ref_picture_id(0), Some(100));
    assert_eq!(header.ref_picture_id(1), Some(200));
    assert_eq!(header.num_spatial_layers(), 3);
    assert_eq!(header.first_active_layer(), 1);
    assert!(header.spatial_layer_resolution_present());
    assert_eq!(header.width(0), Some(640));
    assert_eq!(header.width(1), Some(1280));
    assert_eq!(header.height(0), Some(480));
    assert_eq!(header.height(1), Some(720));
    assert!(header.end_of_picture());

    let got_gof = header.gof();
    assert_eq!(got_gof.num_frames_in_gof(), 2);
    assert_eq!(got_gof.temporal_idx(0), Some(0));
    assert_eq!(got_gof.temporal_idx(1), Some(1));
    assert_eq!(got_gof.temporal_up_switch(0), Some(true));
    assert_eq!(got_gof.num_ref_pics(0), Some(1));
    assert_eq!(got_gof.pid_diff(0, 0), Some(2));
    assert_eq!(got_gof.pid_start(), 10);

    // 境界を超える index へのアクセスは None を返すことを確認する。
    assert_eq!(header.pid_diff(usize::MAX), None);
    assert_eq!(header.ref_picture_id(usize::MAX), None);
    assert_eq!(header.width(usize::MAX), None);
    assert_eq!(header.height(usize::MAX), None);

    // 配列サイズの公開メソッドが libwebrtc の定数と一致することを確認する。
    assert_eq!(constants::max_vp9_ref_pics(), 3);
    assert_eq!(constants::max_vp9_num_spatial_layers(), 8);
}

#[test]
fn gof_info_vp9_full_roundtrip() {
    let mut gof = GofInfoVP9::new();
    gof.set_num_frames_in_gof(3);
    gof.set_temporal_idx(0, 0);
    gof.set_temporal_idx(1, 2);
    gof.set_temporal_idx(2, 1);
    gof.set_temporal_up_switch(0, true);
    gof.set_temporal_up_switch(1, false);
    gof.set_num_ref_pics(0, 2);
    gof.set_pid_diff(0, 0, 4);
    gof.set_pid_diff(0, 1, 1);
    gof.set_pid_start(100);
    assert_eq!(gof.num_frames_in_gof(), 3);
    assert_eq!(gof.temporal_idx(0), Some(0));
    assert_eq!(gof.temporal_idx(1), Some(2));
    assert_eq!(gof.temporal_idx(2), Some(1));
    assert_eq!(gof.temporal_up_switch(0), Some(true));
    assert_eq!(gof.temporal_up_switch(1), Some(false));
    assert_eq!(gof.num_ref_pics(0), Some(2));
    assert_eq!(gof.pid_diff(0, 0), Some(4));
    assert_eq!(gof.pid_diff(0, 1), Some(1));
    assert_eq!(gof.pid_start(), 100);

    // 境界を超える index へのアクセスは None を返すことを確認する。
    assert_eq!(gof.temporal_idx(usize::MAX), None);
    assert_eq!(gof.temporal_up_switch(usize::MAX), None);
    assert_eq!(gof.num_ref_pics(usize::MAX), None);
    assert_eq!(gof.pid_diff(usize::MAX, 0), None);
    assert_eq!(gof.pid_diff(0, usize::MAX), None);

    // 配列サイズの公開メソッドが libwebrtc の定数と一致することを確認する。
    assert_eq!(constants::max_vp9_frames_in_gof(), 0xFF);
    assert_eq!(constants::max_vp9_ref_pics(), 3);

    // Clone がディープコピーされ、元の値と一致することを確認する。
    let cloned = gof.clone();
    assert_eq!(cloned.num_frames_in_gof(), gof.num_frames_in_gof());
    assert_eq!(cloned.temporal_idx(0), gof.temporal_idx(0));
    assert_eq!(cloned.temporal_up_switch(0), gof.temporal_up_switch(0));
    assert_eq!(cloned.pid_diff(0, 0), gof.pid_diff(0, 0));
    assert_eq!(cloned.pid_start(), gof.pid_start());
}

#[test]
#[should_panic(expected = "MAX_FRAMES_IN_GOF")]
fn gof_info_vp9_set_num_frames_in_gof_overflow() {
    let mut gof = GofInfoVP9::new();
    gof.set_num_frames_in_gof(300);
}

#[test]
#[should_panic(expected = "MAX_FRAMES_IN_GOF")]
fn gof_info_vp9_set_temporal_idx_out_of_bounds() {
    let mut gof = GofInfoVP9::new();
    gof.set_temporal_idx(255, 1);
}

#[test]
fn nalu_info_vector_roundtrip() {
    let mut nalu = NaluInfo::new();
    nalu.set_type(7);
    nalu.set_sps_id(3);
    nalu.set_pps_id(4);
    assert_eq!(nalu.type_(), 7);
    assert_eq!(nalu.sps_id(), 3);
    assert_eq!(nalu.pps_id(), 4);

    let mut vec = NaluInfoVector::new(0);
    assert!(vec.is_empty());
    vec.push(&nalu);
    assert_eq!(vec.len(), 1);
    let elem = vec.get(0).expect("要素が存在する想定");
    assert_eq!(elem.type_(), 7);
    assert_eq!(elem.sps_id(), 3);
    assert_eq!(elem.pps_id(), 4);
    assert!(vec.get(1).is_none());
}

#[test]
fn nalu_info_vector_get_mut_and_set() {
    let mut nalu = NaluInfo::new();
    nalu.set_type(7);
    nalu.set_sps_id(3);
    nalu.set_pps_id(4);
    let mut vec = NaluInfoVector::new(0);
    vec.push(&nalu);

    // get_mut で取得したハンドル越しに要素を書き換えられることを確認する。
    {
        let mut element = vec.get_mut(0).expect("要素が存在する想定");
        element.set_type(5);
        element.set_sps_id(1);
        element.set_pps_id(2);
        assert_eq!(element.type_(), 5);
        assert_eq!(element.sps_id(), 1);
        assert_eq!(element.pps_id(), 2);
    }
    // 書き換えがベクタ本体に反映されていることを確認する。
    {
        let element = vec.get(0).expect("要素が存在する想定");
        assert_eq!(element.type_(), 5);
        assert_eq!(element.sps_id(), 1);
        assert_eq!(element.pps_id(), 2);
    }

    // set で要素を丸ごと差し替えられることを確認する。
    let mut other = NaluInfo::new();
    other.set_type(1);
    other.set_sps_id(-1);
    other.set_pps_id(-1);
    assert!(vec.set(0, &other));
    {
        let element = vec.get(0).expect("要素が存在する想定");
        assert_eq!(element.type_(), 1);
        assert_eq!(element.sps_id(), -1);
        assert_eq!(element.pps_id(), -1);
    }

    // 範囲外の index では None / false を返すことを確認する。
    assert!(vec.get_mut(1).is_none());
    assert!(!vec.set(1, &other));
}

#[test]
fn video_frame_type_vector_set() {
    let mut vec = VideoFrameTypeVector::new(0);
    vec.push(VideoFrameType::Key);
    vec.push(VideoFrameType::Delta);

    // 所有型の set で要素を置き換えられることを確認する。
    assert!(vec.set(0, VideoFrameType::Empty));
    assert_eq!(vec.get(0), Some(VideoFrameType::Empty));
    assert_eq!(vec.get(1), Some(VideoFrameType::Delta));

    // VideoFrameTypeVectorRefMut 経由でも同じ要素を置き換えられることを確認する。
    {
        let mut borrowed = vec.as_mut();
        assert!(borrowed.set(1, VideoFrameType::Key));
    }
    assert_eq!(vec.get(0), Some(VideoFrameType::Empty));
    assert_eq!(vec.get(1), Some(VideoFrameType::Key));

    // 範囲外の index では false を返すことを確認する。
    assert!(!vec.set(2, VideoFrameType::Key));
    assert!(!vec.as_mut().set(2, VideoFrameType::Key));
}

#[test]
fn rtp_video_header_h264_full_roundtrip() {
    let mut header = RTPVideoHeaderH264::new();
    header.set_nalu_type(5);
    header.set_packetization_type(H264PacketizationType::FuA);
    header.set_packetization_mode(H264PacketizationMode::SingleNalUnit);

    let mut nalu1 = NaluInfo::new();
    nalu1.set_type(5);
    nalu1.set_sps_id(1);
    nalu1.set_pps_id(2);
    let mut nalu2 = NaluInfo::new();
    nalu2.set_type(1);
    nalu2.set_sps_id(-1);
    nalu2.set_pps_id(-1);
    let mut nalus = NaluInfoVector::new(0);
    nalus.push(&nalu1);
    nalus.push(&nalu2);
    header.set_nalus(&nalus);

    assert_eq!(header.nalu_type(), 5);
    assert_eq!(header.packetization_type(), H264PacketizationType::FuA);
    assert_eq!(
        header.packetization_mode(),
        H264PacketizationMode::SingleNalUnit
    );
    let got = header.nalus();
    assert_eq!(got.len(), 2);
    let e1 = got.get(0).expect("要素が存在する想定");
    assert_eq!(e1.type_(), 5);
    assert_eq!(e1.sps_id(), 1);
    assert_eq!(e1.pps_id(), 2);
    let e2 = got.get(1).expect("要素が存在する想定");
    assert_eq!(e2.type_(), 1);
    assert_eq!(e2.sps_id(), -1);
    assert_eq!(e2.pps_id(), -1);

    // Clone がディープコピーされ、元の値と一致することを確認する。
    let cloned = header.clone();
    assert_eq!(cloned.nalu_type(), header.nalu_type());
    assert_eq!(cloned.packetization_type(), header.packetization_type());
    assert_eq!(cloned.packetization_mode(), header.packetization_mode());
    let cloned_nalus = cloned.nalus();
    assert_eq!(cloned_nalus.len(), 2);
    let e1 = cloned_nalus.get(0).expect("要素が存在する想定");
    assert_eq!(e1.sps_id(), 1);
    let e2 = cloned_nalus.get(1).expect("要素が存在する想定");
    assert_eq!(e2.sps_id(), -1);
}

#[test]
fn audio_codec_type_raw_round_trip() {
    let cases = [
        (AudioCodecType::Other, None),
        (AudioCodecType::Opus, Some("opus")),
        (AudioCodecType::Isac, Some("ISAC")),
        (AudioCodecType::G722, Some("G722")),
        (AudioCodecType::PcmA, Some("PCMA")),
        (AudioCodecType::PcmU, Some("PCMU")),
    ];
    for (codec_type, name) in cases {
        assert_eq!(
            codec_type.to_raw(),
            AudioCodecType::from_raw(codec_type.to_raw()).to_raw()
        );
        assert_eq!(AudioCodecType::from_raw(codec_type.to_raw()), codec_type);
        assert_eq!(codec_type.as_str(), name);
    }
    let unknown = AudioCodecType::from_raw(999);
    assert_eq!(unknown, AudioCodecType::Unknown(999));
    assert_eq!(unknown.to_raw(), 999);
    assert_eq!(unknown.as_str(), None);
    // kOther は 0、kG722 は 5 (kMaxLoggedAudioCodecTypes=6 未満) であることを確認する。
    assert_eq!(AudioCodecType::Other.to_raw(), 0);
    assert_eq!(AudioCodecType::G722.to_raw(), 5);
}

#[test]
fn audio_codec_type_try_from_invalid() {
    let error =
        AudioCodecType::try_from("bogus").expect_err("未知のコーデック名はエラーになる想定です");
    assert!(matches!(error, Error::InvalidAudioCodecType(_)));
}

#[test]
fn audio_encoder_encoded_info_encoder_type_validation() {
    let mut info = AudioEncoderEncodedInfo::new();
    for codec_type in [
        AudioCodecType::Other,
        AudioCodecType::Opus,
        AudioCodecType::Isac,
        AudioCodecType::G722,
        AudioCodecType::PcmA,
        AudioCodecType::PcmU,
    ] {
        info.set_encoder_type(codec_type);
        assert_eq!(info.encoder_type(), codec_type);
    }
}

#[test]
#[should_panic(expected = "encoder_type must be a known codec type")]
fn audio_encoder_encoded_info_encoder_type_unknown_panics() {
    // 範囲外 (6以上) は libwebrtc 内部 OOB になるため panic する。
    let mut info = AudioEncoderEncodedInfo::new();
    info.set_encoder_type(AudioCodecType::Unknown(6));

    // panic するためここには到達しない。到達した場合は panic しなかったことになる。
    assert_eq!(info.encoder_type(), AudioCodecType::Unknown(6));
}

#[test]
fn audio_encoder_encoded_info_redundant_round_trip() {
    let mut info = AudioEncoderEncodedInfo::new();
    assert!(info.redundant().is_empty());
    let mut leaf = AudioEncoderEncodedInfoLeaf::new();
    leaf.set_encoded_bytes(10);
    leaf.set_payload_type(96);
    leaf.set_speech(true);
    info.set_redundant(vec![leaf]);
    let redundant = info.redundant();
    assert_eq!(redundant.len(), 1);
    assert_eq!(redundant[0].encoded_bytes(), 10);
    assert_eq!(redundant[0].payload_type(), 96);
    assert!(redundant[0].speech());
}

struct TestAudioEncoderHandler {
    pub(crate) encoded: bool,
}

impl AudioEncoderHandler for TestAudioEncoderHandler {
    fn sample_rate_hz(&mut self) -> i32 {
        48000
    }
    fn num_channels(&mut self) -> usize {
        2
    }
    fn num_10ms_frames_in_next_packet(&mut self) -> usize {
        1
    }
    fn max_10ms_frames_in_a_packet(&mut self) -> usize {
        4
    }
    fn get_target_bitrate(&mut self) -> i32 {
        32000
    }
    fn encode(
        &mut self,
        _rtp_timestamp: u32,
        _audio: &[i16],
        encoded: &mut BufferRefMut<'_>,
    ) -> AudioEncoderEncodedInfo {
        self.encoded = true;
        encoded.append_data(&[0x01, 0x02, 0x03]);
        let mut info = AudioEncoderEncodedInfo::new();
        info.set_encoded_bytes(encoded.size());
        info.set_payload_type(111);
        info
    }
    fn reset(&mut self) {}
    fn get_frame_length_range(&mut self) -> Option<(i64, i64)> {
        None
    }
}

struct TestAudioEncoderFactoryHandler {
    created: bool,
}

impl AudioEncoderFactoryHandler for TestAudioEncoderFactoryHandler {
    fn get_supported_encoders(&mut self) -> Vec<AudioCodecSpec> {
        vec![AudioCodecSpec::new(
            SdpAudioFormat::new("opus", 48000, 2),
            AudioCodecInfo::new(48000, 2, 32000, 6000, 510000),
        )]
    }
    fn query_audio_encoder(&mut self, _format: SdpAudioFormatRef<'_>) -> Option<AudioCodecInfo> {
        None
    }
    fn create(
        &mut self,
        env: EnvironmentRef<'_>,
        format: SdpAudioFormatRef<'_>,
        _options: &AudioEncoderFactoryOptions,
    ) -> Option<AudioEncoder> {
        assert!(!env.as_ptr().is_null());
        assert_eq!(format.name().expect("名前の取得に失敗しました"), "opus");
        // パラメータを設定していないので空になる。
        assert!(format.parameters().is_empty());
        if self.created {
            return None;
        }
        self.created = true;
        Some(AudioEncoder::new_with_handler(Box::new(
            TestAudioEncoderHandler { encoded: false },
        )))
    }
}

#[test]
fn custom_audio_encoder_factory_roundtrip() {
    let factory = AudioEncoderFactory::new_with_handler(Box::new(TestAudioEncoderFactoryHandler {
        created: false,
    }));
    assert_eq!(factory.get_supported_encoders().len(), 1);
    let env = Environment::new();
    let format = SdpAudioFormat::new("opus", 48000, 2);
    let mut options = AudioEncoderFactoryOptions::new();
    options.set_payload_type(111);
    let mut encoder = factory
        .create(env.as_ref(), format.as_ref(), &options)
        .expect("カスタムエンコーダーの作成に失敗しました");
    assert_eq!(encoder.sample_rate_hz(), 48000);
    assert_eq!(encoder.num_channels(), 2);
    assert_eq!(encoder.num_10ms_frames_in_next_packet(), 1);
    assert_eq!(encoder.max_10ms_frames_in_a_packet(), 4);
    assert_eq!(encoder.get_target_bitrate(), 32000);
    // 既定実装の仕様を確認する (set_dtx は !enable、get_dtx は false)。
    assert!(!encoder.get_dtx());
    assert!(encoder.set_dtx(false));
    assert!(!encoder.set_application(AudioEncoderApplication::Speech));
    let mut buffer = Buffer::new();
    let info = encoder.encode(0, &[0i16; 960], &mut buffer);
    assert_eq!(buffer.size(), 3);
    assert_eq!(info.payload_type(), 111);
    assert!(
        factory
            .create(env.as_ref(), format.as_ref(), &options)
            .is_none(),
        "2 回目の create は None を返す想定です"
    );
}

#[test]
fn custom_audio_encoder_no_output() {
    let mut encoder = AudioEncoder::new_with_handler(Box::new(TestAudioEncoderNoOutputHandler));
    let mut buffer = Buffer::new();
    let info = encoder.encode(0, &[0i16; 960], &mut buffer);
    assert_eq!(buffer.size(), 0);
    assert_eq!(info.encoded_bytes(), 0);
}

struct TestAudioEncoderNoOutputHandler;

impl AudioEncoderHandler for TestAudioEncoderNoOutputHandler {
    fn sample_rate_hz(&mut self) -> i32 {
        48000
    }
    fn num_channels(&mut self) -> usize {
        2
    }
    fn num_10ms_frames_in_next_packet(&mut self) -> usize {
        1
    }
    fn max_10ms_frames_in_a_packet(&mut self) -> usize {
        4
    }
    fn get_target_bitrate(&mut self) -> i32 {
        32000
    }
    fn encode(
        &mut self,
        _rtp_timestamp: u32,
        _audio: &[i16],
        _encoded: &mut BufferRefMut<'_>,
    ) -> AudioEncoderEncodedInfo {
        AudioEncoderEncodedInfo::new()
    }
    fn reset(&mut self) {}
    fn get_frame_length_range(&mut self) -> Option<(i64, i64)> {
        None
    }
}

struct TestAudioDecoderHandler;

impl AudioDecoderHandler for TestAudioDecoderHandler {
    fn sample_rate_hz(&mut self) -> i32 {
        48000
    }
    fn channels(&mut self) -> usize {
        2
    }
    fn decode(
        &mut self,
        _encoded: &[u8],
        _sample_rate_hz: i32,
        decoded: &mut RawBufferWriter<'_, i16>,
    ) -> (i32, AudioSpeechType) {
        // Safety: 呼び出し元が 320 サンプルを確保しており、ここでは 160 サンプルだけを書きます。
        unsafe { decoded.write(&[0x1111i16; 160]) };
        (160, AudioSpeechType::Speech)
    }
    fn reset(&mut self) {}
}

struct TestAudioDecoderFactoryHandler {
    created: bool,
}

impl AudioDecoderFactoryHandler for TestAudioDecoderFactoryHandler {
    fn get_supported_decoders(&mut self) -> Vec<AudioCodecSpec> {
        vec![AudioCodecSpec::new(
            SdpAudioFormat::new("opus", 48000, 2),
            AudioCodecInfo::new(48000, 2, 32000, 6000, 510000),
        )]
    }
    fn is_supported_decoder(&mut self, format: SdpAudioFormatRef<'_>) -> bool {
        format.name().map(|name| name == "opus").unwrap_or(false)
    }
    fn create(
        &mut self,
        env: EnvironmentRef<'_>,
        format: SdpAudioFormatRef<'_>,
    ) -> Option<AudioDecoder> {
        assert!(!env.as_ptr().is_null());
        assert_eq!(format.name().expect("名前の取得に失敗しました"), "opus");
        // パラメータを設定していないので空になる。
        assert!(format.parameters().is_empty());
        if self.created {
            return None;
        }
        self.created = true;
        Some(AudioDecoder::new_with_handler(Box::new(
            TestAudioDecoderHandler,
        )))
    }
}

#[test]
fn custom_audio_decoder_factory_roundtrip() {
    let factory = AudioDecoderFactory::new_with_handler(Box::new(TestAudioDecoderFactoryHandler {
        created: false,
    }));
    assert_eq!(factory.get_supported_decoders().len(), 1);
    let env = Environment::new();
    let format = SdpAudioFormat::new("opus", 48000, 2);
    assert!(factory.is_supported_decoder(format.as_ref()));
    let mut decoder = factory
        .create(env.as_ref(), format.as_ref())
        .expect("カスタムデコーダーの作成に失敗しました");
    assert_eq!(decoder.sample_rate_hz(), 48000);
    assert_eq!(decoder.channels(), 2);
    let mut decoded = [0x7FFFi16; 320];
    let (samples, speech) = decoder.decode(&[0x01, 0x02, 0x03], 48000, &mut decoded);
    assert_eq!(samples, 160);
    assert_eq!(speech, AudioSpeechType::Speech);
    assert!(
        decoded[..160].iter().all(|&v| v == 0x1111),
        "FFI 経由でデコード結果が書き込まれていない想定です"
    );
    assert!(
        decoded[160..].iter().all(|&v| v == 0x7FFF),
        "未書き込み領域の番兵が破壊された想定です"
    );
    assert!(
        factory.create(env.as_ref(), format.as_ref()).is_none(),
        "2 回目の create は None を返す想定です"
    );
}

struct TestComfortNoiseDecoderHandler;

impl AudioDecoderHandler for TestComfortNoiseDecoderHandler {
    fn sample_rate_hz(&mut self) -> i32 {
        48000
    }
    fn channels(&mut self) -> usize {
        2
    }
    fn decode(
        &mut self,
        _encoded: &[u8],
        _sample_rate_hz: i32,
        decoded: &mut RawBufferWriter<'_, i16>,
    ) -> (i32, AudioSpeechType) {
        // Safety: 呼び出し元が 160 サンプルを確保しており、ここでは 80 サンプルだけを書きます。
        unsafe { decoded.write(&[0x2222i16; 80]) };
        (80, AudioSpeechType::ComfortNoise)
    }
    fn reset(&mut self) {}
}

#[test]
fn audio_decoder_comfort_noise_round_trip() {
    let mut decoder = AudioDecoder::new_with_handler(Box::new(TestComfortNoiseDecoderHandler));
    let mut decoded = [0x7FFFi16; 160];
    let (samples, speech) = decoder.decode(&[0x01], 48000, &mut decoded);
    assert_eq!(samples, 80);
    assert_eq!(speech, AudioSpeechType::ComfortNoise);
    assert!(
        decoded[..80].iter().all(|&v| v == 0x2222),
        "快音のデコード結果が書き込まれていない想定です"
    );
    assert!(
        decoded[80..].iter().all(|&v| v == 0x7FFF),
        "未書き込み領域の番兵が破壊された想定です"
    );
}

#[test]
fn audio_decoder_default_queries() {
    // 既定実装は packet_duration が -2 (kNotImplemented)、packet_has_fec / has_decode_plc が false。
    let decoder = AudioDecoder::new_with_handler(Box::new(TestAudioDecoderHandler));
    assert_eq!(decoder.packet_duration(&[0x01, 0x02]), -2);
    assert!(!decoder.packet_has_fec(&[0x01]));
    assert!(!decoder.has_decode_plc());
}

#[test]
fn audio_codec_pair_id_eq_ord() {
    let a = AudioCodecPairId::create();
    let b = a.clone();
    assert!(a == b);
    assert!(a.cmp(&b) == std::cmp::Ordering::Equal);
    assert_eq!(a.numeric_representation(), b.numeric_representation());
}

#[test]
fn audio_encoder_owned_wrapper_methods() {
    let mut encoder =
        AudioEncoder::new_with_handler(Box::new(TestAudioEncoderHandler { encoded: false }));
    // 既定実装の仕様。
    encoder.set_max_playback_rate(48000);
    encoder.disable_audio_network_adaptor();
    assert!(!encoder.enable_audio_network_adaptor(&[0x01]));
    encoder.on_received_rtt(10);
    encoder.on_received_target_audio_bitrate(64000);
    encoder.on_received_overhead(12);
}

#[test]
fn encoded_image_buffer_clone() {
    // 参照カウントで実体を共有する EncodedImageBuffer を複製しても、元のハンドルを drop した後に使えることを確認する。
    let buffer = EncodedImageBuffer::from_bytes(&[1, 2, 3, 4]);
    let buffer_clone = buffer.clone();
    // 同じ実体を指していることを、中身の一致で確認する。
    assert_eq!(
        buffer_clone.data(),
        buffer.data(),
        "EncodedImageBuffer の clone が別の実体を指しています"
    );

    // 元のハンドルを drop しても clone が使えることを確認する。
    drop(buffer);
    assert_eq!(
        buffer_clone.data(),
        &[1, 2, 3, 4],
        "元の EncodedImageBuffer の drop 後に clone が使えません"
    );
}

/// 指定したサンプルレート・サンプル数・周波数・振幅の正弦波を生成する。
fn generate_sine_wave(
    sample_rate_hz: i32,
    samples: usize,
    frequency_hz: f32,
    amplitude: f32,
) -> Vec<f32> {
    let sample_rate_hz = sample_rate_hz as f32;
    (0..samples)
        .map(|i| {
            amplitude
                * (2.0 * std::f32::consts::PI * frequency_hz * i as f32 / sample_rate_hz).sin()
        })
        .collect()
}

#[test]
fn available_cpu_features_flags() {
    // 実行環境の CPU 機能を取得できることを確認する。
    let features = get_available_cpu_features();
    let _ = (features.sse2(), features.avx2(), features.neon());

    // すべてのフラグを false にした値を取得できることを確認する。
    let features = no_available_cpu_features();
    assert!(!features.sse2(), "SSE2 フラグが設定されています");
    assert!(!features.avx2(), "AVX2 フラグが設定されています");
    assert!(!features.neon(), "NEON フラグが設定されています");
}

#[test]
fn voice_activity_detector_scores_sine_wave_higher_than_silence() {
    let cpu_features = get_available_cpu_features();
    let mut vad = VoiceActivityDetectorWrapper::new(&cpu_features, 24000);

    // 24 kHz の 10 ms モノラルフレームを無音と正弦波で用意する。
    let silence = vec![0.0f32; 240];
    let sine_wave = generate_sine_wave(24000, 240, 1000.0, 0.9);

    let silence_probability = vad.analyze(&[&silence]);
    let sine_wave_probability = vad.analyze(&[&sine_wave]);

    // 音声確率が 0.0 以上 1.0 以下であることを確認する。
    assert!(
        (0.0..=1.0).contains(&silence_probability),
        "無音フレームの音声確率が範囲外です: {silence_probability}"
    );
    assert!(
        (0.0..=1.0).contains(&sine_wave_probability),
        "正弦波フレームの音声確率が範囲外です: {sine_wave_probability}"
    );

    // 正弦波フレームの方が無音フレームより音声確率が高いことを確認する。
    assert!(
        sine_wave_probability > silence_probability,
        "正弦波フレームの音声確率が無音フレーム以下です: sine_wave={sine_wave_probability}, silence={silence_probability}"
    );
}

#[test]
fn voice_activity_detector_supports_each_sample_rate() {
    let cpu_features = no_available_cpu_features();

    // 8 kHz / 16 kHz / 48 kHz の 10 ms フレームで生成と解析ができることを確認する。
    for sample_rate_hz in [8000, 16000, 48000] {
        let frame_size = (sample_rate_hz / 100) as usize;
        let frame = generate_sine_wave(sample_rate_hz, frame_size, 1000.0, 0.5);
        let mut vad = VoiceActivityDetectorWrapper::new(&cpu_features, sample_rate_hz);
        let probability = vad.analyze(&[&frame]);
        assert!(
            (0.0..=1.0).contains(&probability),
            "サンプルレート {sample_rate_hz} Hz の音声確率が範囲外です: {probability}"
        );
    }
}

#[test]
fn voice_activity_detector_with_reset_period() {
    let cpu_features = no_available_cpu_features();
    let mut vad = VoiceActivityDetectorWrapper::new_with_reset_period(100, &cpu_features, 16000);
    let frame = vec![0.0f32; 160];
    let probability = vad.analyze(&[&frame]);
    assert!(
        (0.0..=1.0).contains(&probability),
        "リセット周期を指定した VAD の音声確率が範囲外です: {probability}"
    );
}

#[test]
fn audio_frame_remix_and_resample_to_mono_16khz() {
    // 48 kHz ステレオ (10 ms で 480 サンプル) の変換元フレームを生成する。
    let mut src = AudioFrame::new_with_sample_rate_and_channels(48_000, 2);
    assert_eq!(src.samples_per_channel(), 480);
    assert_eq!(src.num_channels(), 2);
    assert_eq!(src.data().len(), 960);

    // 左右チャネルに同じ 440 Hz のサイン波を書き込む。
    {
        let data = src.data_mut();
        assert_eq!(data.len(), 960);
        for (i, sample) in data.iter_mut().enumerate() {
            let t = (i / 2) as f32 / 48_000.0;
            *sample = ((2.0 * std::f32::consts::PI * 440.0 * t).sin() * 10_000.0) as i16;
        }
    }
    src.set_timestamp(1234);
    src.set_elapsed_time_ms(10);
    src.set_ntp_time_ms(20);

    // 16 kHz モノラル (10 ms で 160 サンプル) の変換先フレームを生成する。
    let mut dst = AudioFrame::new_with_sample_rate_and_channels(16_000, 1);
    assert_eq!(dst.samples_per_channel(), 160);
    assert_eq!(dst.num_channels(), 1);

    let mut resampler = PushResamplerInt16::new();
    remix_and_resample(&src, &mut resampler, &mut dst);

    // 変換後のフレームが 160 サンプル・1 チャネル・16 kHz になっていることを確認する。
    assert_eq!(dst.samples_per_channel(), 160);
    assert_eq!(dst.num_channels(), 1);
    assert_eq!(dst.sample_rate_hz(), 16_000);
    assert_eq!(dst.data().len(), 160);
    // 変換元のタイムスタンプ類が引き継がれることを確認する。
    assert_eq!(dst.timestamp(), 1234);
    assert_eq!(dst.elapsed_time_ms(), 10);
    assert_eq!(dst.ntp_time_ms(), 20);
    // 無音にならず実際にサンプルが変換されていることを確認する。
    assert!(dst.data().iter().any(|&sample| sample != 0));
}

#[test]
fn audio_frame_remix_and_resample_keeps_same_layout() {
    // 48 kHz ステレオの変換元フレームに、サンプルごとに異なる値を書き込む。
    let mut src = AudioFrame::new_with_sample_rate_and_channels(48_000, 2);
    {
        let data = src.data_mut();
        for (i, sample) in data.iter_mut().enumerate() {
            *sample = (i as i16).wrapping_mul(3);
        }
    }
    let src_data = src.data().to_vec();

    // 同じ 48 kHz ステレオの変換先フレームを生成する。
    let mut dst = AudioFrame::new_with_sample_rate_and_channels(48_000, 2);
    let mut resampler = PushResamplerInt16::new();
    remix_and_resample(&src, &mut resampler, &mut dst);

    // サンプル数とチャネル数が変わらず、サンプル値もそのままコピーされることを確認する。
    assert_eq!(dst.samples_per_channel(), 480);
    assert_eq!(dst.num_channels(), 2);
    assert_eq!(dst.sample_rate_hz(), 48_000);
    assert_eq!(dst.data(), src_data.as_slice());
}

#[test]
fn audio_frame_remix_and_resample_silence_stays_silent() {
    // 48 kHz ステレオの無音データ (10 ms で 480 サンプル x 2 チャネル) を生成する。
    let src_data = vec![0i16; 960];
    let mut dst = AudioFrame::new_with_sample_rate_and_channels(16_000, 1);
    let mut resampler = PushResamplerInt16::new();
    remix_and_resample_with_interleaved_view(&src_data, 480, 2, 48_000, &mut resampler, &mut dst);

    // 無音の入力を変換した結果がすべて 0 になることを確認する。
    assert_eq!(dst.samples_per_channel(), 160);
    assert_eq!(dst.num_channels(), 1);
    assert!(dst.data().iter().all(|&sample| sample == 0));
}

#[test]
fn push_resampler_int16_resamples_interleaved() {
    // 48 kHz モノラルの 480 サンプルを生成する。
    let src_data: Vec<i16> = (0..480)
        .map(|i| {
            let t = i as f32 / 48_000.0;
            ((2.0 * std::f32::consts::PI * 440.0 * t).sin() * 10_000.0) as i16
        })
        .collect();
    // 16 kHz モノラルの 160 サンプルへ変換する。
    let mut dst_data = vec![0i16; 160];
    let mut resampler = PushResamplerInt16::new_with_config(480, 160, 1);
    resampler.resample(&src_data, 480, 1, &mut dst_data, 160, 1);

    // 変換結果が無音でないことを確認する。
    assert!(dst_data.iter().any(|&sample| sample != 0));
}

#[test]
fn audio_frame_data_mut_with_size_updates_dimensions() {
    // 何も設定されていないフレームはサンプル数もチャネル数も 0 で、ミュートされていることを確認する。
    let mut frame = AudioFrame::new();
    assert_eq!(frame.sample_rate_hz(), 0);
    assert_eq!(frame.samples_per_channel(), 0);
    assert_eq!(frame.num_channels(), 0);
    assert!(frame.muted());
    assert!(frame.data().is_empty());

    // サンプル数とチャネル数を指定して書き込み範囲を更新できることを確認する。
    {
        let data = frame.data_mut_with_size(160, 1);
        assert_eq!(data.len(), 160);
        data.fill(1);
    }
    // 更新後のサンプル数とチャネル数が引数の値になり、ミュートが解除されることを確認する。
    assert_eq!(frame.samples_per_channel(), 160);
    assert_eq!(frame.num_channels(), 1);
    assert!(!frame.muted());
    assert!(frame.data().iter().all(|&sample| sample == 1));
}

#[test]
fn audio_frame_mute_unmute_round_trip() {
    // 生成直後のフレームはミュートされていることを確認する。
    let mut frame = AudioFrame::new_with_sample_rate_and_channels(48_000, 2);
    assert!(frame.muted());
    assert!(frame.data().iter().all(|&sample| sample == 0));

    // data_mut() を呼ぶとミュートが解除され、書き込んだサンプルが data() に反映されることを確認する。
    frame.data_mut()[0] = 1234;
    assert!(!frame.muted());
    assert_eq!(frame.data()[0], 1234);

    // mute() すると data() がすべて 0 になることを確認する。
    frame.mute();
    assert!(frame.muted());
    assert!(frame.data().iter().all(|&sample| sample == 0));

    // ミュート中の data_mut() は全サンプルを 0 で初期化してからミュートを解除することを確認する。
    {
        let data = frame.data_mut();
        assert_eq!(data.len(), 960);
        assert_eq!(data[0], 0);
        data[0] = 5678;
    }
    assert!(!frame.muted());
    assert_eq!(frame.data()[0], 5678);
}

#[test]
fn audio_frame_clone_copies_state() {
    // サンプルとタイムスタンプ類を設定したフレームを生成する。
    let mut src = AudioFrame::new_with_sample_rate_and_channels(48_000, 1);
    src.data_mut()[0] = 1234;
    src.set_timestamp(1234);
    src.set_elapsed_time_ms(10);
    src.set_ntp_time_ms(20);

    // Clone で複製したフレームが元のフレームと同じ状態になることを確認する。
    let cloned = src.clone();
    assert_eq!(cloned.samples_per_channel(), 480);
    assert_eq!(cloned.sample_rate_hz(), 48_000);
    assert_eq!(cloned.num_channels(), 1);
    assert!(!cloned.muted());
    assert_eq!(cloned.data()[0], 1234);
    assert_eq!(cloned.timestamp(), 1234);
    assert_eq!(cloned.elapsed_time_ms(), 10);
    assert_eq!(cloned.ntp_time_ms(), 20);

    // 複製元を書き換えても複製先に影響しないことを確認する。
    src.data_mut()[0] = 5678;
    assert_eq!(cloned.data()[0], 1234);

    // copy_from でも同じ内容を複製できることを確認する。
    let mut copied = AudioFrame::new();
    copied.copy_from(&src);
    assert_eq!(copied.samples_per_channel(), 480);
    assert_eq!(copied.num_channels(), 1);
    assert_eq!(copied.data()[0], 5678);
    assert_eq!(copied.timestamp(), 1234);

    // ミュート状態も複製されることを確認する。
    src.mute();
    let muted = src.clone();
    assert!(muted.muted());
    assert!(muted.data().iter().all(|&sample| sample == 0));
}

#[test]
fn peer_connection_enum_raw_unknown_round_trip() {
    // 未知の値を保持するバリアントを持つ enum が、未知の値をそのまま保持して返すことを確認する。

    // PeerConnectionState
    let value = 123456;
    assert_eq!(
        PeerConnectionState::from_raw(value),
        PeerConnectionState::Unknown(value)
    );
    assert_eq!(PeerConnectionState::Unknown(value).to_raw(), value);

    // IceConnectionState
    assert_eq!(
        IceConnectionState::from_raw(value),
        IceConnectionState::Unknown(value)
    );
    assert_eq!(IceConnectionState::Unknown(value).to_raw(), value);

    // IceGatheringState
    assert_eq!(
        IceGatheringState::from_raw(value),
        IceGatheringState::Unknown(value)
    );
    assert_eq!(IceGatheringState::Unknown(value).to_raw(), value);

    // IceTransportsType
    assert_eq!(
        IceTransportsType::from_raw(value),
        IceTransportsType::Unknown(value)
    );
    assert_eq!(IceTransportsType::Unknown(value).to_raw(), value);

    // DataChannelState
    assert_eq!(
        DataChannelState::from_raw(value),
        DataChannelState::Unknown(value)
    );
    assert_eq!(DataChannelState::Unknown(value).to_raw(), value);

    // DtlsTransportState
    assert_eq!(
        DtlsTransportState::from_raw(value),
        DtlsTransportState::Unknown(value)
    );
    assert_eq!(DtlsTransportState::Unknown(value).to_raw(), value);
}

#[test]
fn ice_transports_type_from_raw_and_to_raw() {
    // C 側の定数と Rust 側の値が双方向に対応していることを確認する。
    let cases = [
        (
            unsafe { ffi::webrtc_PeerConnectionInterface_IceTransportsType_kNone },
            IceTransportsType::None,
        ),
        (
            unsafe { ffi::webrtc_PeerConnectionInterface_IceTransportsType_kRelay },
            IceTransportsType::Relay,
        ),
        (
            unsafe { ffi::webrtc_PeerConnectionInterface_IceTransportsType_kNoHost },
            IceTransportsType::NoHost,
        ),
        (
            unsafe { ffi::webrtc_PeerConnectionInterface_IceTransportsType_kAll },
            IceTransportsType::All,
        ),
    ];
    for (value, expected) in cases {
        assert_eq!(
            IceTransportsType::from_raw(value),
            expected,
            "IceTransportsType の from_raw が定数に対応していません"
        );
        assert_eq!(
            expected.to_raw(),
            value,
            "IceTransportsType の to_raw が定数に対応していません"
        );
    }
}

#[test]
fn rtp_enum_raw_unknown_round_trip() {
    // 未知の値を保持するバリアントを持つ enum が、未知の値をそのまま保持して返すことを確認する。
    let value = 123456;

    // DegradationPreference
    assert_eq!(
        DegradationPreference::from_raw(value),
        DegradationPreference::Unknown(value)
    );
    assert_eq!(DegradationPreference::Unknown(value).to_raw(), value);

    // RtpTransceiverDirection
    assert_eq!(
        RtpTransceiverDirection::from_raw(value),
        RtpTransceiverDirection::Unknown(value)
    );
    assert_eq!(RtpTransceiverDirection::Unknown(value).to_raw(), value);
}

#[test]
fn rtp_transceiver_direction_from_raw_and_to_raw() {
    // C 側の定数と Rust 側の値が双方向に対応していることを確認する。
    let cases = [
        (
            unsafe { ffi::webrtc_RtpTransceiverDirection_kSendRecv },
            RtpTransceiverDirection::SendRecv,
        ),
        (
            unsafe { ffi::webrtc_RtpTransceiverDirection_kSendOnly },
            RtpTransceiverDirection::SendOnly,
        ),
        (
            unsafe { ffi::webrtc_RtpTransceiverDirection_kRecvOnly },
            RtpTransceiverDirection::RecvOnly,
        ),
        (
            unsafe { ffi::webrtc_RtpTransceiverDirection_kInactive },
            RtpTransceiverDirection::Inactive,
        ),
        (
            unsafe { ffi::webrtc_RtpTransceiverDirection_kStopped },
            RtpTransceiverDirection::Stopped,
        ),
    ];
    for (value, expected) in cases {
        assert_eq!(
            RtpTransceiverDirection::from_raw(value),
            expected,
            "RtpTransceiverDirection の from_raw が定数に対応していません"
        );
        assert_eq!(
            expected.to_raw(),
            value,
            "RtpTransceiverDirection の to_raw が定数に対応していません"
        );
    }
}

#[test]
fn audio_enum_raw_unknown_round_trip() {
    // 未知の値を保持するバリアントを持つ enum が、未知の値をそのまま保持して返すことを確認する。
    let value = 123456;

    // MediaSourceState
    assert_eq!(
        MediaSourceState::from_raw(value),
        MediaSourceState::Unknown(value)
    );
    assert_eq!(MediaSourceState::Unknown(value).to_raw(), value);

    // AudioDeviceModuleAudioLayer
    assert_eq!(
        AudioDeviceModuleAudioLayer::from_raw(value),
        AudioDeviceModuleAudioLayer::Unknown(value)
    );
    assert_eq!(AudioDeviceModuleAudioLayer::Unknown(value).to_raw(), value);

    // AudioEncoderApplication
    assert_eq!(
        AudioEncoderApplication::from_raw(value),
        AudioEncoderApplication::Unknown(value)
    );
    assert_eq!(AudioEncoderApplication::Unknown(value).to_raw(), value);

    // AudioSpeechType
    assert_eq!(
        AudioSpeechType::from_raw(value),
        AudioSpeechType::Unknown(value)
    );
    assert_eq!(AudioSpeechType::Unknown(value).to_raw(), value);
}

#[test]
fn video_enum_raw_unknown_round_trip() {
    // 未知の値を保持するバリアントを持つ enum が、未知の値をそのまま保持して返すことを確認する。
    let value = 123456;

    // VideoFrameBufferKind
    assert_eq!(
        VideoFrameBufferKind::from_raw(value),
        VideoFrameBufferKind::Unknown(value)
    );
    assert_eq!(VideoFrameBufferKind::Unknown(value).to_raw(), value);

    // VideoRotation
    assert_eq!(
        VideoRotation::from_raw(value),
        VideoRotation::Unknown(value)
    );
    assert_eq!(VideoRotation::Unknown(value).to_raw(), value);

    // VideoFrameType
    assert_eq!(
        VideoFrameType::from_raw(value),
        VideoFrameType::Unknown(value)
    );
    assert_eq!(VideoFrameType::Unknown(value).to_raw(), value);

    // VideoCodecType
    assert_eq!(
        VideoCodecType::from_raw(value),
        VideoCodecType::Unknown(value)
    );
    assert_eq!(VideoCodecType::Unknown(value).to_raw(), value);

    // VideoCodecStatus
    assert_eq!(
        VideoCodecStatus::from_raw(value),
        VideoCodecStatus::Unknown(value)
    );
    assert_eq!(VideoCodecStatus::Unknown(value).to_raw(), value);

    // VideoContentType
    assert_eq!(
        VideoContentType::from_raw(value),
        VideoContentType::Unknown(value)
    );
    assert_eq!(VideoContentType::Unknown(value).to_raw(), value);

    // DecodeTargetIndication
    assert_eq!(
        DecodeTargetIndication::from_raw(value),
        DecodeTargetIndication::Unknown(value)
    );
    assert_eq!(DecodeTargetIndication::Unknown(value).to_raw(), value);

    // H264PacketizationMode
    assert_eq!(
        H264PacketizationMode::from_raw(value),
        H264PacketizationMode::Unknown(value)
    );
    assert_eq!(H264PacketizationMode::Unknown(value).to_raw(), value);

    // H264PacketizationType
    assert_eq!(
        H264PacketizationType::from_raw(value),
        H264PacketizationType::Unknown(value)
    );
    assert_eq!(H264PacketizationType::Unknown(value).to_raw(), value);
}

#[test]
fn logging_severity_raw_unknown_round_trip() {
    // 未知の値を保持する Unknown バリアントが、未知の値をそのまま保持して返すことを確認する。
    let value = 123456;
    assert_eq!(
        log::Severity::from_raw(value),
        log::Severity::Unknown(value)
    );
    assert_eq!(log::Severity::Unknown(value).to_raw(), value);
}

#[test]
fn libyuv_raw_round_trip() {
    // LibyuvFourcc の raw 値は u32 として扱われることを確認する。
    let argb: u32 = LibyuvFourcc::Argb.to_raw();
    assert_eq!(LibyuvFourcc::from_raw(argb), Some(LibyuvFourcc::Argb));
    let bgra: u32 = LibyuvFourcc::Bgra.to_raw();
    assert_eq!(LibyuvFourcc::from_raw(bgra), Some(LibyuvFourcc::Bgra));
    let mjpg: u32 = LibyuvFourcc::Mjpg.to_raw();
    assert_eq!(LibyuvFourcc::from_raw(mjpg), Some(LibyuvFourcc::Mjpg));

    // LibyuvFourcc は未知の値に対して None を返すことを確認する。
    assert_eq!(LibyuvFourcc::from_raw(u32::MAX), None);

    // LibyuvRotationMode は既知の値が from_raw と to_raw で往復することを確認する。
    for mode in [
        LibyuvRotationMode::Rotate0,
        LibyuvRotationMode::Rotate90,
        LibyuvRotationMode::Rotate180,
        LibyuvRotationMode::Rotate270,
    ] {
        assert_eq!(LibyuvRotationMode::from_raw(mode.to_raw()), Some(mode));
    }

    // LibyuvRotationMode は未知の値に対して None を返すことを確認する。
    assert_eq!(LibyuvRotationMode::from_raw(999), None);
}

#[test]
fn video_encoder_encoded_image_callback_result_error_raw_round_trip() {
    // raw 値が C API の定数と一致し、from_raw と to_raw で往復することを確認する。
    let ok = i64::from(
        ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_Error_webrtc_VideoEncoder_EncodedImageCallback_Result_Error_OK,
    ) as i32;
    let error_send_failed = i64::from(
        ffi::webrtc_VideoEncoder_EncodedImageCallback_Result_Error_webrtc_VideoEncoder_EncodedImageCallback_Result_Error_ERROR_SEND_FAILED,
    ) as i32;
    assert_eq!(VideoEncoderEncodedImageCallbackResultError::Ok.to_raw(), ok);
    assert_eq!(
        VideoEncoderEncodedImageCallbackResultError::ErrorSendFailed.to_raw(),
        error_send_failed
    );
    assert_eq!(
        VideoEncoderEncodedImageCallbackResultError::from_raw(ok),
        Some(VideoEncoderEncodedImageCallbackResultError::Ok)
    );
    assert_eq!(
        VideoEncoderEncodedImageCallbackResultError::from_raw(error_send_failed),
        Some(VideoEncoderEncodedImageCallbackResultError::ErrorSendFailed)
    );

    // 未知の値は None を返すことを確認する。
    assert_eq!(
        VideoEncoderEncodedImageCallbackResultError::from_raw(999),
        None
    );
}
