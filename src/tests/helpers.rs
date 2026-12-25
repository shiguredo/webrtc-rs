//! テスト用の共通ヘルパー。

use crate::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

/// Offer / Answer の生成完了を待つための observer ハンドラ。
struct CreateDescriptionHandler {
    /// 生成された SDP または失敗した理由の送り先。
    tx: mpsc::Sender<Result<String>>,
}

impl CreateSessionDescriptionObserverHandler for CreateDescriptionHandler {
    fn on_success(&mut self, desc: SessionDescription) {
        let _ = self.tx.send(desc.to_string());
    }

    fn on_failure(&mut self, err: RtcError) {
        let _ = self.tx.send(Err(err.into()));
    }
}

/// Local / Remote Description の設定完了を待つための observer ハンドラ。
struct SetDescriptionHandler {
    /// 設定が成功したかどうかの送り先。
    tx: mpsc::Sender<bool>,
}

impl SetLocalDescriptionObserverHandler for SetDescriptionHandler {
    fn on_set_local_description_complete(&mut self, error: RtcError) {
        let _ = self.tx.send(error.ok());
    }
}

impl SetRemoteDescriptionObserverHandler for SetDescriptionHandler {
    fn on_set_remote_description_complete(&mut self, error: RtcError) {
        let _ = self.tx.send(error.ok());
    }
}

/// Offer を生成して SDP を返す。
pub(super) fn create_offer(pc: &PeerConnection) -> String {
    create_description(pc, false)
}

/// Answer を生成して SDP を返す。
pub(super) fn create_answer(pc: &PeerConnection) -> String {
    create_description(pc, true)
}

/// Offer または Answer を生成して SDP を返す。
fn create_description(pc: &PeerConnection, is_answer: bool) -> String {
    let (tx, rx) = mpsc::channel();
    let mut observer =
        CreateSessionDescriptionObserver::new_with_handler(Box::new(CreateDescriptionHandler {
            tx,
        }));
    let options = PeerConnectionOfferAnswerOptions::new();
    if is_answer {
        pc.create_answer(&mut observer, &options);
    } else {
        pc.create_offer(&mut observer, &options);
    }
    let timeout_message = if is_answer {
        "createAnswer がタイムアウトしました"
    } else {
        "createOffer がタイムアウトしました"
    };
    let failure_message = if is_answer {
        "createAnswer が失敗しました"
    } else {
        "createOffer が失敗しました"
    };
    rx.recv_timeout(Duration::from_secs(10))
        .expect(timeout_message)
        .expect(failure_message)
}

/// Local Description を設定し、完了を待つ。
pub(super) fn set_local_description(pc: &PeerConnection, sdp_type: SdpType, sdp: &str) {
    let (tx, rx) = mpsc::channel();
    let observer =
        SetLocalDescriptionObserver::new_with_handler(Box::new(SetDescriptionHandler { tx }));
    let description =
        SessionDescription::new(sdp_type, sdp).expect("SessionDescription の生成に失敗しました");
    pc.set_local_description(description, &observer);
    assert!(
        rx.recv_timeout(Duration::from_secs(10))
            .expect("setLocalDescription がタイムアウトしました"),
        "setLocalDescription が失敗しました"
    );
}

/// Remote Description を設定し、完了を待つ。
pub(super) fn set_remote_description(pc: &PeerConnection, sdp_type: SdpType, sdp: &str) {
    let (tx, rx) = mpsc::channel();
    let observer =
        SetRemoteDescriptionObserver::new_with_handler(Box::new(SetDescriptionHandler { tx }));
    let description =
        SessionDescription::new(sdp_type, sdp).expect("SessionDescription の生成に失敗しました");
    pc.set_remote_description(description, &observer);
    assert!(
        rx.recv_timeout(Duration::from_secs(10))
            .expect("setRemoteDescription がタイムアウトしました"),
        "setRemoteDescription が失敗しました"
    );
}

/// observer が受け取った ICE candidate の情報。
struct IceCandidateInfo {
    /// SDP のメディア識別子。取得できなかった場合はエラー。
    sdp_mid: Result<String>,
    /// SDP のメディア行番号。
    sdp_mline_index: i32,
    /// candidate 文字列。取得できなかった場合はエラー。
    candidate: Result<String>,
}

/// ICE candidate と接続状態をテストへ渡す observer。
struct ConnectionObserver {
    /// ICE candidate の送り先。
    candidates: mpsc::Sender<IceCandidateInfo>,
    /// 接続状態の送り先。
    states: mpsc::Sender<PeerConnectionState>,
    /// 受信トラックの receiver の送り先。送信側の observer は `None`。
    receiver: Option<mpsc::Sender<RtpReceiver>>,
}

impl PeerConnectionObserverHandler for ConnectionObserver {
    fn on_connection_change(&mut self, new_state: PeerConnectionState) {
        let _ = self.states.send(new_state);
    }

    fn on_ice_candidate(&mut self, candidate: IceCandidateRef<'_>) {
        let _ = self.candidates.send(IceCandidateInfo {
            sdp_mid: candidate.sdp_mid(),
            sdp_mline_index: candidate.sdp_mline_index(),
            candidate: candidate.to_string(),
        });
    }

    fn on_track(&mut self, transceiver: RtpTransceiver) {
        if let Some(receiver) = &self.receiver {
            let _ = receiver.send(transceiver.receiver());
        }
    }
}

/// 受け取った ICE candidate を相手側の PeerConnection へ登録する。
fn add_candidates(pc: &PeerConnection, rx: &mpsc::Receiver<IceCandidateInfo>) {
    while let Ok(info) = rx.try_recv() {
        let sdp_mid = info
            .sdp_mid
            .expect("ICE candidate の sdp_mid の取得に失敗しました");
        let candidate_string = info
            .candidate
            .expect("ICE candidate の文字列の取得に失敗しました");
        let candidate = IceCandidate::new(&sdp_mid, info.sdp_mline_index, &candidate_string)
            .expect("IceCandidate の生成に失敗しました");
        pc.add_ice_candidate(&candidate)
            .expect("ICE candidate の追加に失敗しました");
    }
}

/// PCM を注入する専用スレッド。
///
/// 破棄時に注入を止めてスレッドを join する。AudioTransport は ADM より先に破棄され得るため、
/// join が完了した後に transport を呼び出さないことが重要である。
struct AudioFeeder {
    /// 注入スレッドを止めるためのフラグ。
    stop: Arc<AtomicBool>,
    /// 注入スレッドのハンドル。
    handle: Option<std::thread::JoinHandle<()>>,
}

impl AudioFeeder {
    /// PCM の注入を開始する。
    fn start(transport: Arc<Mutex<Option<AudioTransportPtr>>>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_for_thread = Arc::clone(&stop);
        let handle = std::thread::spawn(move || {
            // 10 ms 分の 48 kHz モノラル 16 bit PCM を実時間に合わせて注入する。
            let mut samples = [0i16; 480];
            let mut sample_index = 0u64;
            let mut next_frame_time = Instant::now();
            while !stop_for_thread.load(Ordering::Relaxed) {
                // 440 Hz のサイン波を生成する。
                for sample in samples.iter_mut() {
                    let angle = (sample_index as f64) * 440.0 * std::f64::consts::TAU / 48000.0;
                    *sample = (angle.sin() * 3000.0) as i16;
                    sample_index += 1;
                }
                let estimated_capture_time_ns = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0, |elapsed| elapsed.as_nanos() as i64);
                // transport は録音開始前に登録され、録音停止時に None に戻る。
                // ロックはこの行で解放されるため、FFI 呼び出しの間は保持しない。
                let transport = *transport.lock().expect("transport のロックに失敗しました");
                if let Some(transport) = transport {
                    let mut new_mic_level = 0;
                    // Safety: samples は 480 サンプル分の有効なメモリを指し、
                    // new_mic_level はこの呼び出しの間だけ書き込み先として渡す。
                    unsafe {
                        transport.recorded_data_is_available(
                            samples.as_ptr() as *const u8,
                            samples.len(),
                            2,
                            1,
                            48000,
                            0,
                            0,
                            0,
                            false,
                            &mut new_mic_level,
                            Some(estimated_capture_time_ns),
                        );
                    }
                }
                // 実時間に合わせて 10 ms 待つ。
                next_frame_time += Duration::from_millis(10);
                let now = Instant::now();
                if next_frame_time > now {
                    std::thread::sleep(next_frame_time - now);
                } else {
                    // 注入が追いつかない場合でも待ち時間を溜めずに次のフレームへ進む。
                    next_frame_time = now;
                }
            }
        });
        Self {
            stop,
            handle: Some(handle),
        }
    }
}

impl Drop for AudioFeeder {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// テスト用の PCM 入力を持つ ADM ハンドラ。
struct PcmAudioDeviceModuleHandler {
    /// libwebrtc が登録した AudioTransport。録音開始前に登録される。
    transport: Arc<Mutex<Option<AudioTransportPtr>>>,
    /// playout が開始されているかどうか。
    playing: bool,
    /// PCM を注入するスレッド。録音中だけ保持する。
    feeder: Option<AudioFeeder>,
}

impl AudioDeviceModuleHandler for PcmAudioDeviceModuleHandler {
    fn register_audio_callback(&mut self, audio_transport: Option<AudioTransportPtr>) -> i32 {
        *self
            .transport
            .lock()
            .expect("transport のロックに失敗しました") = audio_transport;
        0
    }

    fn init(&mut self) -> i32 {
        0
    }

    fn initialized(&self) -> bool {
        true
    }

    // 受信音声は再生しないが、libwebrtc が playout を開始できるよう成功を返す。
    fn playout_is_available(&mut self, available: &mut bool) -> i32 {
        *available = true;
        0
    }

    fn init_playout(&mut self) -> i32 {
        0
    }

    fn playout_is_initialized(&self) -> bool {
        true
    }

    fn start_playout(&mut self) -> i32 {
        self.playing = true;
        0
    }

    fn stop_playout(&mut self) -> i32 {
        self.playing = false;
        0
    }

    fn playing(&self) -> bool {
        self.playing
    }

    fn recording_is_available(&mut self, available: &mut bool) -> i32 {
        *available = true;
        0
    }

    fn init_recording(&mut self) -> i32 {
        0
    }

    fn recording_is_initialized(&self) -> bool {
        true
    }

    fn start_recording(&mut self) -> i32 {
        if self.feeder.is_none() {
            self.feeder = Some(AudioFeeder::start(Arc::clone(&self.transport)));
        }
        0
    }

    fn stop_recording(&mut self) -> i32 {
        // AudioTransport が破棄される前に注入スレッドを止める。
        self.feeder = None;
        0
    }

    fn recording(&self) -> bool {
        self.feeder.is_some()
    }
}

/// PCM 入力を注入する ADM を生成する。
fn create_pcm_audio_device_module(thread: &Thread) -> AudioDeviceModule {
    let transport = Arc::new(Mutex::new(None));
    unsafe {
        AudioDeviceModule::new_with_handler(
            thread,
            Box::new(PcmAudioDeviceModuleHandler {
                transport,
                playing: false,
                feeder: None,
            }),
        )
    }
}

/// 接続に使う ADM の音声入力。
#[derive(Clone, Copy)]
pub(super) enum AudioInput {
    /// PCM を注入する ADM を使う。
    Pcm,
    /// 音声を供給しない Dummy の ADM を使う。
    ///
    /// 独自 [AudioTrackSource] から音声を注入するテスト用。ADM からも PCM を注入すると、
    /// 同じ送信ストリームへ 2 つのスレッドから音声が届いて libwebrtc の race checker が
    /// 失敗するため、ADM から音声を供給しない。
    Dummy,
}

/// 指定した音声入力の ADM を使う音声の送受信 PeerConnection を接続し、テスト本体を実行する。
///
/// 接続後に [PeerConnectionFactory]、送信側の [RtpSender]、受信側の [RtpReceiver] を渡す。
/// 呼び出し側は事前に Winsock を初期化しておくこと。
pub(super) fn with_connected_audio_peers_and_factory<F>(input: AudioInput, test: F)
where
    F: FnOnce(&PeerConnectionFactory, &mut RtpSender, &mut RtpReceiver),
{
    let mut network = Thread::new_with_socket_server();
    let mut signaling = Thread::new();
    network.start();
    signaling.start();
    // Dummy の ADM は生成に Environment を必要とする。ADM より長く生存させる。
    let environment = Environment::new();
    let adm = match input {
        AudioInput::Pcm => create_pcm_audio_device_module(&network),
        AudioInput::Dummy => unsafe {
            AudioDeviceModule::new(&network, &environment, AudioDeviceModuleAudioLayer::Dummy)
        }
        .expect("AudioDeviceModule の生成に失敗しました"),
    };

    let dec_audio = AudioDecoderFactory::builtin();
    let enc_audio = AudioEncoderFactory::builtin();
    let apb = AudioProcessingBuilder::new_builtin();
    let mut deps_factory =
        PeerConnectionFactoryDependencies::from_params(PeerConnectionFactoryDependenciesParams {
            network_thread: &network,
            signaling_thread: &signaling,
            adm: Some(adm),
        });
    deps_factory.set_audio_encoder_factory(&enc_audio);
    deps_factory.set_audio_decoder_factory(&dec_audio);
    deps_factory.set_audio_processing_builder(apb);
    deps_factory.enable_media();
    let factory = PeerConnectionFactory::create_modular(deps_factory)
        .expect("PeerConnectionFactory の生成に失敗しました");

    let pc_config = PeerConnectionRtcConfiguration::new();
    let (offer_candidates_tx, offer_candidates_rx) = mpsc::channel::<IceCandidateInfo>();
    let (offer_states_tx, offer_states_rx) = mpsc::channel::<PeerConnectionState>();
    let offer_observer = PeerConnectionObserver::new_with_handler(Box::new(ConnectionObserver {
        candidates: offer_candidates_tx,
        states: offer_states_tx,
        receiver: None,
    }));
    let offer_deps = PeerConnectionDependencies::new(&offer_observer);
    let offer_pc = PeerConnection::create(&factory, &pc_config, offer_deps)
        .expect("送信側 PeerConnection の生成に失敗しました");

    let (answer_candidates_tx, answer_candidates_rx) = mpsc::channel::<IceCandidateInfo>();
    let (answer_states_tx, answer_states_rx) = mpsc::channel::<PeerConnectionState>();
    let (receiver_tx, receiver_rx) = mpsc::channel::<RtpReceiver>();
    let answer_observer = PeerConnectionObserver::new_with_handler(Box::new(ConnectionObserver {
        candidates: answer_candidates_tx,
        states: answer_states_tx,
        receiver: Some(receiver_tx),
    }));
    let answer_deps = PeerConnectionDependencies::new(&answer_observer);
    let answer_pc = PeerConnection::create(&factory, &pc_config, answer_deps)
        .expect("受信側 PeerConnection の生成に失敗しました");

    let options = AudioOptions::new();
    let source = factory
        .create_audio_source(&options)
        .expect("AudioSource の生成に失敗しました");
    let track = factory
        .create_audio_track(&source, "audio-frame-transformer")
        .expect("AudioTrack の生成に失敗しました");
    let stream_track = track.cast_to_media_stream_track();
    let mut stream_ids = StringVector::new(0);
    stream_ids.push(&CxxString::from_str("stream-0"));
    let mut sender = offer_pc
        .add_track(&stream_track, &stream_ids)
        .expect("AddTrack が失敗しました");

    let offer_sdp = create_offer(&offer_pc);
    set_local_description(&offer_pc, SdpType::Offer, &offer_sdp);
    set_remote_description(&answer_pc, SdpType::Offer, &offer_sdp);
    let mut receiver = receiver_rx
        .recv_timeout(Duration::from_secs(10))
        .expect("on_track がタイムアウトしました");
    let answer_sdp = create_answer(&answer_pc);
    set_local_description(&answer_pc, SdpType::Answer, &answer_sdp);
    set_remote_description(&offer_pc, SdpType::Answer, &answer_sdp);

    let mut offer_connected = false;
    let mut answer_connected = false;
    let deadline = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline {
        add_candidates(&answer_pc, &offer_candidates_rx);
        add_candidates(&offer_pc, &answer_candidates_rx);
        for state in offer_states_rx.try_iter() {
            if state == PeerConnectionState::Connected {
                offer_connected = true;
            }
        }
        for state in answer_states_rx.try_iter() {
            if state == PeerConnectionState::Connected {
                answer_connected = true;
            }
        }
        if offer_connected && answer_connected {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        offer_connected && answer_connected,
        "PeerConnection が Connected になりませんでした"
    );

    test(&factory, &mut sender, &mut receiver);
}
