use crate::const_non_null::ConstNonNull;
use crate::helper::handler::{HandlerState, create_with_handler, destroy_handler};
use crate::helper::non_null::{expect_non_null, expect_non_null_const};
use crate::helper::optional::set_optional_object;
use crate::helper::out_param::{call_with_out, call_with_out_and_error, call_with_void_and_error};
use crate::helper::ref_count::{
    AudioTrackHandle, AudioTrackSourceHandle, ConnectionContextHandle, DataChannelHandle,
    DtlsTransportHandle, MediaStreamHandle, PeerConnectionFactoryHandle, PeerConnectionHandle,
    RtpReceiverHandle, RtpSenderHandle, RtpTransceiverHandle, SetLocalDescriptionObserverHandle,
    SetRemoteDescriptionObserverHandle, VideoTrackHandle,
};
use crate::{
    AudioDecoderFactory, AudioDeviceModule, AudioEncoderFactory, AudioOptions,
    AudioProcessingBuilder, AudioTrack, AudioTrackSource, CxxString, DataChannel, DataChannelInit,
    DtlsTransport, Environment, Error, IceCandidate, IceCandidateRef, MediaStream,
    MediaStreamTrack, MediaType, RTCStatsReport, Result, RtcError, RtcEventLogFactory,
    RtpCapabilities, RtpReceiver, RtpSender, RtpTransceiver, RtpTransceiverInit,
    SSLCertificateVerifier, SSLIdentity, ScopedRef, SessionDescription, StringVector, Thread,
    VideoDecoderFactory, VideoEncoderFactory, VideoTrack, VideoTrackSource, ffi,
};
use std::marker::PhantomData;
use std::os::raw::{c_char, c_void};
use std::ptr::NonNull;

/// [PeerConnectionFactoryDependencies::from_params] が受け取る依存。
///
/// ここに含まれる値は依存の生成時に確定し、以後 setter で差し替えることはできない。
pub struct PeerConnectionFactoryDependenciesParams<'a> {
    /// factory がネットワーク処理とメディア処理を実行するスレッド。start 済みであること。
    pub network_thread: &'a Thread,
    /// factory を生成するスレッド、および接続のシグナリングを扱うスレッド。start 済みであること。
    pub signaling_thread: &'a Thread,
    /// factory が使う ADM。`None` の場合は ADM が設定されない。
    pub adm: Option<AudioDeviceModule>,
}

/// PeerConnectionFactoryDependencies のラッパー。
/// スレッドやファクトリーのライフサイクルは呼び出し側で管理する。
pub struct PeerConnectionFactoryDependencies<'a> {
    raw: NonNull<ffi::webrtc_PeerConnectionFactoryDependencies>,
    /// [PeerConnectionFactoryDependencies::from_params] に渡された `Thread` の借用を保持する。
    /// 借用をこの型に結び付けて、`Thread` がこの型より長生きすることを型で要求する。
    _marker: PhantomData<&'a Thread>,
}

unsafe impl Send for PeerConnectionFactoryDependencies<'_> {}

impl<'a> PeerConnectionFactoryDependencies<'a> {
    /// スレッドと ADM を受け取って依存を生成する。
    ///
    /// `params` の各値はこの時点で確定し、以後 setter で差し替えることはできない。
    ///
    /// 渡した `Thread` は、返り値とそこから生成した factory が生存している間は停止させないこと。
    ///
    /// # Panics
    ///
    /// `params.adm` がメソッドを実行するスレッドが `params.network_thread` と異なる場合。
    pub fn from_params(params: PeerConnectionFactoryDependenciesParams<'a>) -> Self {
        let network_raw = params.network_thread.raw();
        let signaling_raw = params.signaling_thread.raw();
        // ADM のスレッドの検査は依存を確保する前に行う。確保した後に panic すると、返り値を
        // 構築できないため確保した依存を解放する手段が無くなる。
        if let Some(adm) = &params.adm {
            assert!(
                adm.runs_on(network_raw),
                "params.adm must run on the thread params.network_thread points to"
            );
        }
        let raw = expect_non_null(
            unsafe { ffi::webrtc_PeerConnectionFactoryDependencies_new() },
            "webrtc_PeerConnectionFactoryDependencies_new",
        );
        unsafe {
            ffi::webrtc_PeerConnectionFactoryDependencies_set_network_thread(
                raw.as_ptr(),
                network_raw.as_ptr(),
            );
            ffi::webrtc_PeerConnectionFactoryDependencies_set_signaling_thread(
                raw.as_ptr(),
                signaling_raw.as_ptr(),
            );
        }
        if let Some(adm) = &params.adm {
            // Safety: ADM がメソッドを実行するスレッドが network thread と一致することをこの関数の
            // 冒頭で確認しており、libwebrtc はそのスレッドから ADM を利用する。
            let adm_raw_ref = unsafe { adm.as_refcounted_ptr() };
            unsafe {
                ffi::webrtc_PeerConnectionFactoryDependencies_set_adm(raw.as_ptr(), adm_raw_ref);
            }
        }
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    /// PeerConnectionFactory が使う Environment を設定する。
    ///
    /// 設定しない場合は既定の Environment が使われる。
    pub fn set_env(&mut self, env: Option<Environment>) {
        set_optional_object(
            env,
            |env| env.as_ptr(),
            |has, env| unsafe {
                ffi::webrtc_PeerConnectionFactoryDependencies_set_env(self.raw.as_ptr(), has, env)
            },
        );
    }

    pub fn set_audio_encoder_factory(&mut self, factory: &AudioEncoderFactory) {
        let raw_ref = factory.as_refcounted_ptr();
        unsafe {
            ffi::webrtc_PeerConnectionFactoryDependencies_set_audio_encoder_factory(
                self.raw.as_ptr(),
                raw_ref,
            );
        }
    }

    pub fn set_audio_decoder_factory(&mut self, factory: &AudioDecoderFactory) {
        let raw_ref = factory.as_refcounted_ptr();
        unsafe {
            ffi::webrtc_PeerConnectionFactoryDependencies_set_audio_decoder_factory(
                self.raw.as_ptr(),
                raw_ref,
            );
        }
    }

    pub fn set_audio_processing_builder(&mut self, builder: AudioProcessingBuilder) {
        let raw = builder.into_raw();
        unsafe {
            ffi::webrtc_PeerConnectionFactoryDependencies_set_audio_processing_builder(
                self.raw.as_ptr(),
                raw,
            );
        }
    }

    pub fn set_event_log_factory(&mut self, factory: RtcEventLogFactory) {
        let raw = factory.into_raw();
        unsafe {
            ffi::webrtc_PeerConnectionFactoryDependencies_set_event_log_factory(
                self.raw.as_ptr(),
                raw,
            );
        }
    }

    pub fn set_video_encoder_factory(&mut self, factory: VideoEncoderFactory) {
        let raw = factory.into_raw();
        unsafe {
            ffi::webrtc_PeerConnectionFactoryDependencies_set_video_encoder_factory(
                self.raw.as_ptr(),
                raw,
            );
        }
    }

    pub fn set_video_decoder_factory(&mut self, factory: VideoDecoderFactory) {
        let raw = factory.into_raw();
        unsafe {
            ffi::webrtc_PeerConnectionFactoryDependencies_set_video_decoder_factory(
                self.raw.as_ptr(),
                raw,
            );
        }
    }

    pub fn enable_media(&mut self) {
        unsafe { ffi::webrtc_EnableMedia(self.raw.as_ptr()) };
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_PeerConnectionFactoryDependencies {
        self.raw.as_ptr()
    }
}

impl Drop for PeerConnectionFactoryDependencies<'_> {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_PeerConnectionFactoryDependencies_delete(self.raw.as_ptr()) };
    }
}

/// PeerConnectionFactoryInterface::Options のラッパー。
pub struct PeerConnectionFactoryOptions {
    raw: NonNull<ffi::webrtc_PeerConnectionFactoryInterface_Options>,
}

unsafe impl Send for PeerConnectionFactoryOptions {}

impl PeerConnectionFactoryOptions {
    pub fn new() -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_PeerConnectionFactoryInterface_Options_new() },
            "webrtc_PeerConnectionFactoryInterface_Options_new",
        );
        Self { raw }
    }

    pub fn set_disable_encryption(&mut self, disable: bool) {
        unsafe {
            ffi::webrtc_PeerConnectionFactoryInterface_Options_set_disable_encryption(
                self.raw.as_ptr(),
                if disable { 1 } else { 0 },
            );
        }
    }

    pub fn set_ssl_max_version(&mut self, version: i32) {
        unsafe {
            ffi::webrtc_PeerConnectionFactoryInterface_Options_set_ssl_max_version(
                self.raw.as_ptr(),
                version,
            );
        }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_PeerConnectionFactoryInterface_Options {
        self.raw.as_ptr()
    }
}

impl Default for PeerConnectionFactoryOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for PeerConnectionFactoryOptions {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_PeerConnectionFactoryInterface_Options_delete(self.raw.as_ptr()) };
    }
}

/// PeerConnectionFactoryInterface のラッパー。
pub struct PeerConnectionFactory {
    raw_ref: ScopedRef<PeerConnectionFactoryHandle>,
}

unsafe impl Send for PeerConnectionFactory {}

// ここで生成する PeerConnectionFactoryInterface の実体はシーケンシャルにする Proxy 経由で
// アクセスするためスレッドセーフに使用できる。
// ref: https://source.chromium.org/chromium/chromium/src/+/main:third_party/webrtc/pc/peer_connection_factory_proxy.h;l=32-59;drc=ef55be496e45889ace33ace4b05094ca19cb499b
unsafe impl Sync for PeerConnectionFactory {}

impl PeerConnectionFactory {
    /// CreateModularPeerConnectionFactory 相当を生成する。
    pub fn create_modular(deps: PeerConnectionFactoryDependencies) -> Result<Self> {
        let raw =
            NonNull::new(unsafe { ffi::webrtc_CreateModularPeerConnectionFactory(deps.as_ptr()) })
                .ok_or(Error::NullPointer(
                    "webrtc_CreateModularPeerConnectionFactory",
                ))?;
        let raw_ref = ScopedRef::<PeerConnectionFactoryHandle>::from_raw(raw);
        Ok(Self { raw_ref })
    }

    /// CreateModularPeerConnectionFactory 相当を生成し、ConnectionContext も同時に返す。
    pub fn create_modular_with_context(
        deps: PeerConnectionFactoryDependencies,
    ) -> Result<(Self, ConnectionContext)> {
        let mut out_context = std::ptr::null_mut();
        let factory_raw = NonNull::new(unsafe {
            ffi::webrtc_CreateModularPeerConnectionFactoryWithContext(
                deps.as_ptr(),
                &mut out_context,
            )
        })
        .ok_or(Error::NullPointer(
            "webrtc_CreateModularPeerConnectionFactoryWithContext factory",
        ))?;
        let factory_raw_ref = ScopedRef::<PeerConnectionFactoryHandle>::from_raw(factory_raw);
        let context_raw = NonNull::new(out_context).ok_or(Error::NullPointer(
            "webrtc_CreateModularPeerConnectionFactoryWithContext context",
        ))?;
        let context_raw_ref = ScopedRef::<ConnectionContextHandle>::from_raw(context_raw);
        Ok((
            Self {
                raw_ref: factory_raw_ref,
            },
            ConnectionContext::from_scoped_ref(context_raw_ref),
        ))
    }

    pub fn set_options(&self, options: &PeerConnectionFactoryOptions) {
        unsafe {
            ffi::webrtc_PeerConnectionFactoryInterface_SetOptions(self.as_ptr(), options.as_ptr())
        };
    }

    pub fn get_rtp_sender_capabilities(&self, media_type: MediaType) -> RtpCapabilities {
        let raw = expect_non_null(
            unsafe {
                ffi::webrtc_PeerConnectionFactoryInterface_GetRtpSenderCapabilities(
                    self.as_ptr(),
                    media_type.to_raw(),
                )
            },
            "webrtc_PeerConnectionFactoryInterface_GetRtpSenderCapabilities",
        );
        RtpCapabilities::from_raw(raw)
    }

    pub fn get_rtp_receiver_capabilities(&self, media_type: MediaType) -> RtpCapabilities {
        let raw = expect_non_null(
            unsafe {
                ffi::webrtc_PeerConnectionFactoryInterface_GetRtpReceiverCapabilities(
                    self.as_ptr(),
                    media_type.to_raw(),
                )
            },
            "webrtc_PeerConnectionFactoryInterface_GetRtpReceiverCapabilities",
        );
        RtpCapabilities::from_raw(raw)
    }

    pub fn create_video_track(
        &self,
        source: &VideoTrackSource,
        track_id: &str,
    ) -> Result<VideoTrack> {
        let out = call_with_out(
            "webrtc_PeerConnectionFactoryInterface_CreateVideoTrack",
            |out| unsafe {
                ffi::webrtc_PeerConnectionFactoryInterface_CreateVideoTrack(
                    self.raw_ref.as_ptr(),
                    source.as_refcounted_ptr(),
                    track_id.as_ptr() as *const _,
                    track_id.len(),
                    out,
                );
            },
        )?;
        let raw_ref = ScopedRef::<VideoTrackHandle>::from_raw(out);
        Ok(VideoTrack::from_scoped_ref(raw_ref))
    }

    pub fn create_audio_source(&self, options: &AudioOptions) -> Result<AudioTrackSource> {
        let out = call_with_out(
            "webrtc_PeerConnectionFactoryInterface_CreateAudioSource",
            |out| unsafe {
                ffi::webrtc_PeerConnectionFactoryInterface_CreateAudioSource(
                    self.raw_ref.as_ptr(),
                    options.as_ptr(),
                    out,
                );
            },
        )?;
        let raw_ref = ScopedRef::<AudioTrackSourceHandle>::from_raw(out);
        Ok(AudioTrackSource::from_scoped_ref(raw_ref))
    }

    pub fn create_audio_track(
        &self,
        source: &AudioTrackSource,
        track_id: &str,
    ) -> Result<AudioTrack> {
        let out = call_with_out(
            "webrtc_PeerConnectionFactoryInterface_CreateAudioTrack",
            |out| unsafe {
                ffi::webrtc_PeerConnectionFactoryInterface_CreateAudioTrack(
                    self.raw_ref.as_ptr(),
                    source.as_refcounted_ptr(),
                    track_id.as_ptr() as *const _,
                    track_id.len(),
                    out,
                );
            },
        )?;
        let raw_ref = ScopedRef::<AudioTrackHandle>::from_raw(out);
        Ok(AudioTrack::from_scoped_ref(raw_ref))
    }

    pub fn create_local_media_stream(&self, stream_id: &str) -> Result<MediaStream> {
        let out = call_with_out(
            "webrtc_PeerConnectionFactoryInterface_CreateLocalMediaStream",
            |out| unsafe {
                ffi::webrtc_PeerConnectionFactoryInterface_CreateLocalMediaStream(
                    self.raw_ref.as_ptr(),
                    stream_id.as_ptr() as *const _,
                    stream_id.len(),
                    out,
                );
            },
        )?;
        let raw_ref = ScopedRef::<MediaStreamHandle>::from_raw(out);
        Ok(MediaStream::from_scoped_ref(raw_ref))
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_PeerConnectionFactoryInterface {
        self.raw_ref.as_ptr()
    }
}

impl Clone for PeerConnectionFactory {
    fn clone(&self) -> Self {
        Self {
            raw_ref: ScopedRef::clone(&self.raw_ref),
        }
    }
}

/// webrtc::ConnectionContext のラッパー。
pub struct ConnectionContext {
    raw_ref: ScopedRef<ConnectionContextHandle>,
}

unsafe impl Send for ConnectionContext {}

// webrtc::ConnectionContext はスレッドセーフではないが、C ラッパー側で signaling thread 経由で
// アクセスするようにしているため、Rust 側では Sync を実装しても問題ない。
unsafe impl Sync for ConnectionContext {}

impl ConnectionContext {
    pub(crate) fn from_scoped_ref(raw_ref: ScopedRef<ConnectionContextHandle>) -> Self {
        Self { raw_ref }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_ConnectionContext {
        self.raw_ref.as_ptr()
    }

    /// default の NetworkManager を借用する。
    pub fn default_network_manager(&self) -> NetworkManagerRef<'_> {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_ConnectionContext_default_network_manager(self.as_ptr()) },
            "webrtc_ConnectionContext_default_network_manager",
        );
        NetworkManagerRef::from_raw(raw)
    }

    /// default の PacketSocketFactory を借用する。
    pub fn default_socket_factory(&self) -> PacketSocketFactoryRef<'_> {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_ConnectionContext_default_socket_factory(self.as_ptr()) },
            "webrtc_ConnectionContext_default_socket_factory",
        );
        PacketSocketFactoryRef::from_raw(raw)
    }
}

impl Clone for ConnectionContext {
    fn clone(&self) -> Self {
        Self {
            raw_ref: ScopedRef::clone(&self.raw_ref),
        }
    }
}

/// rtc::NetworkManager への借用ラッパー。
///
/// このライブラリでは、借用ラッパー Ref では `ConstNonNull` で保持して `#[derive(Clone, Copy)]` し、
/// 可変借用ラッパー RefMut では [NonNull] で保持して derive しないというルールになっている。
///
/// しかしこの借用ラッパーは他の Ref と違い、内部ポインタを `ConstNonNull` ではなく [NonNull] で保持する。
/// つまり書き換え可能な NetworkManager* であるにも関わらず、複数の借用を可能としている。
/// これで問題ない理由は以下の通りである。
///
/// - Rust 側に可変参照を持つメソッドが存在せず、ポインタを取り出す手段しか公開していない
/// - C++ 側のメソッドには同一スレッドからアクセスしなければならない実行時の仕様がある
///
/// これによって、Rust 側は複数の借用を行っても何もできず、C++ 側は常にシーケンシャルにアクセス
/// されることが保証されている。
/// そのため内部ポインタは NonNull だが、Rust 側としては Ref として扱うことにする。
#[derive(Clone, Copy)]
pub struct NetworkManagerRef<'a> {
    raw: NonNull<ffi::webrtc_NetworkManager>,
    _marker: PhantomData<&'a ConnectionContext>,
}

unsafe impl<'a> Send for NetworkManagerRef<'a> {}

impl<'a> NetworkManagerRef<'a> {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_NetworkManager>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn as_ptr(&self) -> *const ffi::webrtc_NetworkManager {
        self.raw.as_ptr()
    }

    /// C API に渡すための可変ポインタ。
    pub(crate) fn as_mut_ptr(&self) -> *mut ffi::webrtc_NetworkManager {
        self.raw.as_ptr()
    }
}

/// rtc::PacketSocketFactory への借用ラッパー。
///
/// 借用先の扱いは [NetworkManagerRef] と同じ。
#[derive(Clone, Copy)]
pub struct PacketSocketFactoryRef<'a> {
    raw: NonNull<ffi::webrtc_PacketSocketFactory>,
    _marker: PhantomData<&'a ConnectionContext>,
}

unsafe impl<'a> Send for PacketSocketFactoryRef<'a> {}

impl<'a> PacketSocketFactoryRef<'a> {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_PacketSocketFactory>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn as_ptr(&self) -> *const ffi::webrtc_PacketSocketFactory {
        self.raw.as_ptr()
    }

    /// C API に渡すための可変ポインタ。
    pub(crate) fn as_mut_ptr(&self) -> *mut ffi::webrtc_PacketSocketFactory {
        self.raw.as_ptr()
    }
}

/// PeerConnectionInterface::RTCConfiguration のラッパー。
pub struct PeerConnectionRtcConfiguration {
    raw: NonNull<ffi::webrtc_PeerConnectionInterface_RTCConfiguration>,
}

unsafe impl Send for PeerConnectionRtcConfiguration {}

impl PeerConnectionRtcConfiguration {
    pub fn new() -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_PeerConnectionInterface_RTCConfiguration_new() },
            "webrtc_PeerConnectionInterface_RTCConfiguration_new",
        );
        Self { raw }
    }

    pub fn set_type(&mut self, ice_type: IceTransportsType) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCConfiguration_set_type(
                self.raw.as_ptr(),
                ice_type.to_raw(),
            );
        }
    }

    /// DataChannel 未生成でも SDP に DataChannel 用の m=application セクションを常にネゴシエートする。
    pub fn set_always_negotiate_data_channels(&mut self, enable: bool) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCConfiguration_set_always_negotiate_data_channels(
                self.raw.as_ptr(),
                enable as i32,
            );
        }
    }

    /// CPU アダプテーション（負荷に応じて映像のフレームレートや解像度を自動調整する機能）が
    /// 有効かどうかを返す。
    pub fn cpu_adaptation(&self) -> bool {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCConfiguration_cpu_adaptation(self.raw.as_ptr())
                != 0
        }
    }

    /// CPU アダプテーションの有効 / 無効を設定する。
    pub fn set_cpu_adaptation(&mut self, enable: bool) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCConfiguration_set_cpu_adaptation(
                self.raw.as_ptr(),
                enable as i32,
            );
        }
    }

    /// 受信側の音声 jitter buffer (NetEq) が保持できるパケット数の上限を返す。
    pub fn audio_jitter_buffer_max_packets(&self) -> i32 {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCConfiguration_get_audio_jitter_buffer_max_packets(
                self.raw.as_ptr(),
            )
        }
    }

    /// 受信側の音声 jitter buffer (NetEq) が保持できるパケット数の上限を設定する。
    pub fn set_audio_jitter_buffer_max_packets(&mut self, packets: i32) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCConfiguration_set_audio_jitter_buffer_max_packets(
                self.raw.as_ptr(),
                packets,
            );
        }
    }

    /// 受信側の音声 jitter buffer (NetEq) の fast accelerate モードの有効/無効を返す。
    pub fn audio_jitter_buffer_fast_accelerate(&self) -> bool {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCConfiguration_get_audio_jitter_buffer_fast_accelerate(
                self.raw.as_ptr(),
            ) != 0
        }
    }

    /// 受信側の音声 jitter buffer (NetEq) の fast accelerate モードの有効/無効を設定する。
    pub fn set_audio_jitter_buffer_fast_accelerate(&mut self, enable: bool) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCConfiguration_set_audio_jitter_buffer_fast_accelerate(
                self.raw.as_ptr(),
                enable as i32,
            );
        }
    }

    /// 受信側の音声 jitter buffer (NetEq) の base minimum delay (ミリ秒) を返す。
    pub fn audio_jitter_buffer_min_delay_ms(&self) -> i32 {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCConfiguration_get_audio_jitter_buffer_min_delay_ms(
                self.raw.as_ptr(),
            )
        }
    }

    /// 受信側の音声 jitter buffer (NetEq) の base minimum delay (ミリ秒) を設定する。
    pub fn set_audio_jitter_buffer_min_delay_ms(&mut self, delay_ms: i32) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCConfiguration_set_audio_jitter_buffer_min_delay_ms(
                self.raw.as_ptr(),
                delay_ms,
            );
        }
    }

    /// servers の読み取り専用の借用を返す。寿命は self に束縛される。
    pub fn servers(&self) -> IceServerVectorRef<'_> {
        let raw = expect_non_null(
            unsafe {
                ffi::webrtc_PeerConnectionInterface_RTCConfiguration_get_servers(self.raw.as_ptr())
            },
            "webrtc_PeerConnectionInterface_RTCConfiguration_get_servers",
        );
        IceServerVectorRef::from_raw(ConstNonNull::from(raw))
    }

    /// servers の書き換え用の借用を返す。寿命は self に束縛される。
    pub fn servers_mut(&mut self) -> IceServerVectorRefMut<'_> {
        let raw = expect_non_null(
            unsafe {
                ffi::webrtc_PeerConnectionInterface_RTCConfiguration_get_servers(self.raw.as_ptr())
            },
            "webrtc_PeerConnectionInterface_RTCConfiguration_get_servers",
        );
        IceServerVectorRefMut::from_raw(raw)
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_PeerConnectionInterface_RTCConfiguration {
        self.raw.as_ptr()
    }
}

impl Default for PeerConnectionRtcConfiguration {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for PeerConnectionRtcConfiguration {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_PeerConnectionInterface_RTCConfiguration_delete(self.raw.as_ptr()) };
    }
}

/// IceTransportsType のラッパー。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IceTransportsType {
    None,
    Relay,
    NoHost,
    All,
    Unknown(i32),
}

impl IceTransportsType {
    pub fn from_raw(value: i32) -> Self {
        if value == unsafe { ffi::webrtc_PeerConnectionInterface_IceTransportsType_kNone } {
            Self::None
        } else if value == unsafe { ffi::webrtc_PeerConnectionInterface_IceTransportsType_kRelay } {
            Self::Relay
        } else if value == unsafe { ffi::webrtc_PeerConnectionInterface_IceTransportsType_kNoHost }
        {
            Self::NoHost
        } else if value == unsafe { ffi::webrtc_PeerConnectionInterface_IceTransportsType_kAll } {
            Self::All
        } else {
            Self::Unknown(value)
        }
    }

    pub fn to_raw(self) -> i32 {
        match self {
            IceTransportsType::None => unsafe {
                ffi::webrtc_PeerConnectionInterface_IceTransportsType_kNone
            },
            IceTransportsType::Relay => unsafe {
                ffi::webrtc_PeerConnectionInterface_IceTransportsType_kRelay
            },
            IceTransportsType::NoHost => unsafe {
                ffi::webrtc_PeerConnectionInterface_IceTransportsType_kNoHost
            },
            IceTransportsType::All => unsafe {
                ffi::webrtc_PeerConnectionInterface_IceTransportsType_kAll
            },
            IceTransportsType::Unknown(v) => v,
        }
    }
}

/// TlsCertPolicy のラッパー。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TlsCertPolicy {
    Secure,
    InsecureNoCheck,
    Unknown(i32),
}

impl TlsCertPolicy {
    pub fn from_raw(value: i32) -> Self {
        unsafe {
            if value == ffi::webrtc_PeerConnectionInterface_TlsCertPolicy_kTlsCertPolicySecure {
                TlsCertPolicy::Secure
            } else if value
                == ffi::webrtc_PeerConnectionInterface_TlsCertPolicy_kTlsCertPolicyInsecureNoCheck
            {
                TlsCertPolicy::InsecureNoCheck
            } else {
                TlsCertPolicy::Unknown(value)
            }
        }
    }

    pub fn to_raw(self) -> i32 {
        match self {
            TlsCertPolicy::Secure => unsafe {
                ffi::webrtc_PeerConnectionInterface_TlsCertPolicy_kTlsCertPolicySecure
            },
            TlsCertPolicy::InsecureNoCheck => unsafe {
                ffi::webrtc_PeerConnectionInterface_TlsCertPolicy_kTlsCertPolicyInsecureNoCheck
            },
            TlsCertPolicy::Unknown(v) => v,
        }
    }
}

/// PeerConnectionInterface::IceServer のラッパー。
pub struct IceServer {
    raw: NonNull<ffi::webrtc_PeerConnectionInterface_IceServer>,
}

unsafe impl Send for IceServer {}

impl IceServer {
    pub fn new() -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_PeerConnectionInterface_IceServer_new() },
            "webrtc_PeerConnectionInterface_IceServer_new",
        );
        Self { raw }
    }

    pub fn add_url(&mut self, url: &str) {
        self.as_mut().add_url(url);
    }

    pub fn urls_len(&self) -> usize {
        self.as_ref().urls_len()
    }

    pub fn set_username(&mut self, username: &str) {
        self.as_mut().set_username(username);
    }

    pub fn set_password(&mut self, password: &str) {
        self.as_mut().set_password(password);
    }

    pub fn set_tls_cert_policy(&mut self, tls_cert_policy: TlsCertPolicy) {
        self.as_mut().set_tls_cert_policy(tls_cert_policy);
    }

    /// TURN-TLS 接続でクライアント認証 (mTLS) に使用する SSLIdentity を設定する。
    pub fn set_tls_client_identity(&mut self, identity: SSLIdentity) {
        self.as_mut().set_tls_client_identity(identity);
    }

    pub fn as_ref(&self) -> IceServerRef<'_> {
        IceServerRef::from_raw(ConstNonNull::from(self.raw))
    }

    pub fn as_mut(&mut self) -> IceServerRefMut<'_> {
        IceServerRefMut::from_raw(self.raw)
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_PeerConnectionInterface_IceServer {
        self.raw.as_ptr()
    }
}

impl Default for IceServer {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for IceServer {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_PeerConnectionInterface_IceServer_delete(self.raw.as_ptr()) };
    }
}

/// IceServer への借用ラッパー。
#[derive(Clone, Copy)]
pub struct IceServerRef<'a> {
    raw: ConstNonNull<ffi::webrtc_PeerConnectionInterface_IceServer>,
    _marker: PhantomData<&'a ffi::webrtc_PeerConnectionInterface_IceServer>,
}

unsafe impl<'a> Send for IceServerRef<'a> {}

impl<'a> IceServerRef<'a> {
    pub(crate) fn from_raw(
        raw: ConstNonNull<ffi::webrtc_PeerConnectionInterface_IceServer>,
    ) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn as_ptr(&self) -> *const ffi::webrtc_PeerConnectionInterface_IceServer {
        self.raw.as_ptr()
    }

    pub fn urls_len(&self) -> usize {
        let urls = unsafe {
            ffi::webrtc_PeerConnectionInterface_IceServer_get_urls_const(self.raw.as_ptr())
        };
        let len = unsafe { ffi::std_string_vector_size(urls) };
        len.max(0) as usize
    }
}

/// IceServer への可変借用ラッパー。
pub struct IceServerRefMut<'a> {
    raw: NonNull<ffi::webrtc_PeerConnectionInterface_IceServer>,
    _marker: PhantomData<&'a mut ffi::webrtc_PeerConnectionInterface_IceServer>,
    cref: IceServerRef<'a>,
}

unsafe impl<'a> Send for IceServerRefMut<'a> {}

impl<'a> IceServerRefMut<'a> {
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_PeerConnectionInterface_IceServer>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: IceServerRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_PeerConnectionInterface_IceServer {
        self.raw.as_ptr()
    }

    pub fn add_url(&mut self, url: &str) {
        let urls =
            unsafe { ffi::webrtc_PeerConnectionInterface_IceServer_get_urls(self.raw.as_ptr()) };
        let cxx = CxxString::from_str(url);
        unsafe { ffi::std_string_vector_push_back(urls, cxx.as_ptr()) };
    }

    pub fn set_username(&mut self, username: &str) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_IceServer_set_username(
                self.raw.as_ptr(),
                username.as_ptr() as *const _,
                username.len(),
            );
        }
    }

    pub fn set_password(&mut self, password: &str) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_IceServer_set_password(
                self.raw.as_ptr(),
                password.as_ptr() as *const _,
                password.len(),
            );
        }
    }

    pub fn set_tls_cert_policy(&mut self, tls_cert_policy: TlsCertPolicy) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_IceServer_set_tls_cert_policy(
                self.raw.as_ptr(),
                tls_cert_policy.to_raw(),
            );
        }
    }

    /// TURN-TLS 接続でクライアント認証 (mTLS) に使用する SSLIdentity を設定する。
    pub fn set_tls_client_identity(&mut self, identity: SSLIdentity) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_IceServer_set_tls_client_identity(
                self.raw.as_ptr(),
                identity.into_raw(),
            );
        }
    }
    pub fn as_ref(&self) -> IceServerRef<'_> {
        self.cref
    }

    pub fn urls_len(&self) -> usize {
        self.cref.urls_len()
    }
}

/// PeerConnectionInterface::IceServer_vector の所有ラッパー。
pub struct IceServerVector {
    raw: NonNull<ffi::webrtc_PeerConnectionInterface_IceServer_vector>,
}

unsafe impl Send for IceServerVector {}

impl IceServerVector {
    pub fn new(size: usize) -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_PeerConnectionInterface_IceServer_vector_new(size) },
            "webrtc_PeerConnectionInterface_IceServer_vector_new",
        );
        Self { raw }
    }

    pub fn len(&self) -> usize {
        self.as_ref().len()
    }

    pub fn is_empty(&self) -> bool {
        self.as_ref().is_empty()
    }

    pub fn get(&self, index: usize) -> Option<IceServerRef<'_>> {
        self.as_ref().get(index)
    }

    /// index の要素を書き換えるための可変ハンドルを返す。
    /// 範囲外の index では `None` を返す。
    pub fn get_mut(&mut self, index: usize) -> Option<IceServerRefMut<'_>> {
        if index >= self.len() {
            return None;
        }
        // 返すハンドルのライフタイムを self の可変借用に縛るため、
        // as_mut() の戻り値 (一時値) には委譲せず、ここでハンドルを組み立てる。
        let raw = expect_non_null(
            unsafe {
                ffi::webrtc_PeerConnectionInterface_IceServer_vector_get(
                    self.raw.as_ptr(),
                    index as i32,
                )
            },
            "webrtc_PeerConnectionInterface_IceServer_vector_get",
        );
        Some(IceServerRefMut::from_raw(raw))
    }

    /// index の要素を server で置き換える。
    /// 範囲外の index では `false` を返す。
    pub fn set(&mut self, index: usize, server: &IceServer) -> bool {
        self.as_mut().set(index, server)
    }

    pub fn push(&mut self, server: &IceServer) {
        self.as_mut().push(server);
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_PeerConnectionInterface_IceServer_vector {
        self.raw.as_ptr()
    }

    pub fn as_ref(&self) -> IceServerVectorRef<'_> {
        IceServerVectorRef::from_raw(ConstNonNull::from(self.raw))
    }

    pub fn as_mut(&mut self) -> IceServerVectorRefMut<'_> {
        IceServerVectorRefMut::from_raw(self.raw)
    }
}

impl Drop for IceServerVector {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_PeerConnectionInterface_IceServer_vector_delete(self.raw.as_ptr()) };
    }
}

/// RTCConfiguration 内部の servers を借用するためのラッパー。
#[derive(Clone, Copy)]
pub struct IceServerVectorRef<'a> {
    raw: ConstNonNull<ffi::webrtc_PeerConnectionInterface_IceServer_vector>,
    _marker: PhantomData<&'a ffi::webrtc_PeerConnectionInterface_RTCConfiguration>,
}

unsafe impl<'a> Send for IceServerVectorRef<'a> {}

impl<'a> IceServerVectorRef<'a> {
    pub(crate) fn from_raw(
        raw: ConstNonNull<ffi::webrtc_PeerConnectionInterface_IceServer_vector>,
    ) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    pub fn len(&self) -> usize {
        let len =
            unsafe { ffi::webrtc_PeerConnectionInterface_IceServer_vector_size(self.raw.as_ptr()) };
        len.max(0) as usize
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, index: usize) -> Option<IceServerRef<'a>> {
        let len = self.len();
        if index >= len {
            return None;
        }
        let raw = expect_non_null_const(
            unsafe {
                ffi::webrtc_PeerConnectionInterface_IceServer_vector_get_const(
                    self.raw.as_ptr(),
                    index as i32,
                )
            },
            "webrtc_PeerConnectionInterface_IceServer_vector_get_const",
        );
        Some(IceServerRef::from_raw(raw))
    }
}

/// RTCConfiguration 内部の servers を書き換えるための可変借用ラッパー。
pub struct IceServerVectorRefMut<'a> {
    raw: NonNull<ffi::webrtc_PeerConnectionInterface_IceServer_vector>,
    _marker: PhantomData<&'a mut ffi::webrtc_PeerConnectionInterface_IceServer_vector>,
    cref: IceServerVectorRef<'a>,
}

unsafe impl<'a> Send for IceServerVectorRefMut<'a> {}

impl<'a> IceServerVectorRefMut<'a> {
    pub(crate) fn from_raw(
        raw: NonNull<ffi::webrtc_PeerConnectionInterface_IceServer_vector>,
    ) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: IceServerVectorRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    pub fn as_mut_ptr(&self) -> *mut ffi::webrtc_PeerConnectionInterface_IceServer_vector {
        self.raw.as_ptr()
    }

    pub fn push(&mut self, server: &IceServer) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_IceServer_vector_push_back(
                self.raw.as_ptr(),
                server.as_ptr(),
            );
        }
    }

    /// index の要素を server で置き換える。
    /// 範囲外の index では `false` を返す。
    pub fn set(&mut self, index: usize, server: &IceServer) -> bool {
        if index >= self.len() {
            return false;
        }
        unsafe {
            ffi::webrtc_PeerConnectionInterface_IceServer_vector_set(
                self.raw.as_ptr(),
                index as i32,
                server.as_ptr(),
            );
        }
        true
    }

    pub fn as_ref(&self) -> IceServerVectorRef<'_> {
        self.cref
    }

    pub fn len(&self) -> usize {
        self.cref.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cref.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<IceServerRef<'_>> {
        self.cref.get(index)
    }

    /// index の要素を書き換えるための可変ハンドルを返す。
    /// 範囲外の index では `None` を返す。
    pub fn get_mut(&mut self, index: usize) -> Option<IceServerRefMut<'_>> {
        if index >= self.len() {
            return None;
        }
        // 書き換え用のハンドルを返すため、可変参照を返す非 const 版の get を使う。
        let raw = expect_non_null(
            unsafe {
                ffi::webrtc_PeerConnectionInterface_IceServer_vector_get(
                    self.raw.as_ptr(),
                    index as i32,
                )
            },
            "webrtc_PeerConnectionInterface_IceServer_vector_get",
        );
        Some(IceServerRefMut::from_raw(raw))
    }
}

/// RTCOfferAnswerOptions のラッパー。
pub struct PeerConnectionOfferAnswerOptions {
    raw: NonNull<ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions>,
}

unsafe impl Send for PeerConnectionOfferAnswerOptions {}

impl PeerConnectionOfferAnswerOptions {
    pub fn new() -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_new() },
            "webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_new",
        );
        Self { raw }
    }

    pub fn offer_to_receive_video(&self) -> i32 {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_get_offer_to_receive_video(
                self.raw.as_ptr(),
            )
        }
    }

    pub fn set_offer_to_receive_video(&mut self, value: i32) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_set_offer_to_receive_video(
                self.raw.as_ptr(),
                value,
            );
        }
    }

    pub fn offer_to_receive_audio(&self) -> i32 {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_get_offer_to_receive_audio(
                self.raw.as_ptr(),
            )
        }
    }

    pub fn set_offer_to_receive_audio(&mut self, value: i32) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_set_offer_to_receive_audio(
                self.raw.as_ptr(),
                value,
            );
        }
    }

    pub fn voice_activity_detection(&self) -> bool {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_get_voice_activity_detection(
                self.raw.as_ptr(),
            ) != 0
        }
    }

    pub fn set_voice_activity_detection(&mut self, enable: bool) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_set_voice_activity_detection(
                self.raw.as_ptr(),
                if enable { 1 } else { 0 },
            );
        }
    }

    pub fn ice_restart(&self) -> bool {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_get_ice_restart(
                self.raw.as_ptr(),
            ) != 0
        }
    }

    pub fn set_ice_restart(&mut self, enable: bool) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_set_ice_restart(
                self.raw.as_ptr(),
                if enable { 1 } else { 0 },
            );
        }
    }

    pub fn use_rtp_mux(&self) -> bool {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_get_use_rtp_mux(
                self.raw.as_ptr(),
            ) != 0
        }
    }

    pub fn set_use_rtp_mux(&mut self, enable: bool) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_set_use_rtp_mux(
                self.raw.as_ptr(),
                if enable { 1 } else { 0 },
            );
        }
    }

    pub fn raw_packetization_for_video(&self) -> bool {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_get_raw_packetization_for_video(
                self.raw.as_ptr(),
            ) != 0
        }
    }

    pub fn set_raw_packetization_for_video(&mut self, enable: bool) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_set_raw_packetization_for_video(
                self.raw.as_ptr(),
                if enable { 1 } else { 0 },
            );
        }
    }

    pub fn num_simulcast_layers(&self) -> i32 {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_get_num_simulcast_layers(
                self.raw.as_ptr(),
            )
        }
    }

    pub fn set_num_simulcast_layers(&mut self, num: i32) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_set_num_simulcast_layers(
                self.raw.as_ptr(),
                num,
            );
        }
    }

    pub fn use_obsolete_sctp_sdp(&self) -> bool {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_get_use_obsolete_sctp_sdp(
                self.raw.as_ptr(),
            ) != 0
        }
    }

    pub fn set_use_obsolete_sctp_sdp(&mut self, enable: bool) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_set_use_obsolete_sctp_sdp(
                self.raw.as_ptr(),
                if enable { 1 } else { 0 },
            );
        }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions {
        self.raw.as_ptr()
    }
}

impl Default for PeerConnectionOfferAnswerOptions {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for PeerConnectionOfferAnswerOptions {
    fn drop(&mut self) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_RTCOfferAnswerOptions_delete(self.raw.as_ptr())
        };
    }
}

/// SignalingState のラッパー。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalingState {
    Stable,
    HaveLocalOffer,
    HaveRemoteOffer,
    HaveLocalPranswer,
    HaveRemotePranswer,
    Closed,
    Unknown(i32),
}

impl SignalingState {
    pub fn from_raw(v: i32) -> Self {
        unsafe {
            if v == ffi::webrtc_PeerConnectionInterface_SignalingState_kStable {
                SignalingState::Stable
            } else if v == ffi::webrtc_PeerConnectionInterface_SignalingState_kHaveLocalOffer {
                SignalingState::HaveLocalOffer
            } else if v == ffi::webrtc_PeerConnectionInterface_SignalingState_kHaveRemoteOffer {
                SignalingState::HaveRemoteOffer
            } else if v == ffi::webrtc_PeerConnectionInterface_SignalingState_kHaveLocalPranswer {
                SignalingState::HaveLocalPranswer
            } else if v == ffi::webrtc_PeerConnectionInterface_SignalingState_kHaveRemotePranswer {
                SignalingState::HaveRemotePranswer
            } else if v == ffi::webrtc_PeerConnectionInterface_SignalingState_kClosed {
                SignalingState::Closed
            } else {
                SignalingState::Unknown(v)
            }
        }
    }

    pub fn to_raw(self) -> i32 {
        match self {
            SignalingState::Stable => unsafe {
                ffi::webrtc_PeerConnectionInterface_SignalingState_kStable
            },
            SignalingState::HaveLocalOffer => unsafe {
                ffi::webrtc_PeerConnectionInterface_SignalingState_kHaveLocalOffer
            },
            SignalingState::HaveRemoteOffer => unsafe {
                ffi::webrtc_PeerConnectionInterface_SignalingState_kHaveRemoteOffer
            },
            SignalingState::HaveLocalPranswer => unsafe {
                ffi::webrtc_PeerConnectionInterface_SignalingState_kHaveLocalPranswer
            },
            SignalingState::HaveRemotePranswer => unsafe {
                ffi::webrtc_PeerConnectionInterface_SignalingState_kHaveRemotePranswer
            },
            SignalingState::Closed => unsafe {
                ffi::webrtc_PeerConnectionInterface_SignalingState_kClosed
            },
            SignalingState::Unknown(v) => v,
        }
    }
}

/// PeerConnectionState のラッパー。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PeerConnectionState {
    New,
    Connecting,
    Connected,
    Disconnected,
    Failed,
    Closed,
    Unknown(i32),
}

impl PeerConnectionState {
    pub fn from_raw(v: i32) -> Self {
        unsafe {
            if v == ffi::webrtc_PeerConnectionInterface_PeerConnectionState_kNew {
                PeerConnectionState::New
            } else if v == ffi::webrtc_PeerConnectionInterface_PeerConnectionState_kConnecting {
                PeerConnectionState::Connecting
            } else if v == ffi::webrtc_PeerConnectionInterface_PeerConnectionState_kConnected {
                PeerConnectionState::Connected
            } else if v == ffi::webrtc_PeerConnectionInterface_PeerConnectionState_kDisconnected {
                PeerConnectionState::Disconnected
            } else if v == ffi::webrtc_PeerConnectionInterface_PeerConnectionState_kFailed {
                PeerConnectionState::Failed
            } else if v == ffi::webrtc_PeerConnectionInterface_PeerConnectionState_kClosed {
                PeerConnectionState::Closed
            } else {
                PeerConnectionState::Unknown(v)
            }
        }
    }

    pub fn to_raw(self) -> i32 {
        match self {
            PeerConnectionState::New => unsafe {
                ffi::webrtc_PeerConnectionInterface_PeerConnectionState_kNew
            },
            PeerConnectionState::Connecting => unsafe {
                ffi::webrtc_PeerConnectionInterface_PeerConnectionState_kConnecting
            },
            PeerConnectionState::Connected => unsafe {
                ffi::webrtc_PeerConnectionInterface_PeerConnectionState_kConnected
            },
            PeerConnectionState::Disconnected => unsafe {
                ffi::webrtc_PeerConnectionInterface_PeerConnectionState_kDisconnected
            },
            PeerConnectionState::Failed => unsafe {
                ffi::webrtc_PeerConnectionInterface_PeerConnectionState_kFailed
            },
            PeerConnectionState::Closed => unsafe {
                ffi::webrtc_PeerConnectionInterface_PeerConnectionState_kClosed
            },
            PeerConnectionState::Unknown(v) => v,
        }
    }
}

/// IceConnectionState のラッパー。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IceConnectionState {
    New,
    Checking,
    Connected,
    Completed,
    Failed,
    Disconnected,
    Closed,
    Max,
    Unknown(i32),
}

impl IceConnectionState {
    pub fn from_raw(v: i32) -> Self {
        unsafe {
            if v == ffi::webrtc_PeerConnectionInterface_IceConnectionState_kIceConnectionNew {
                IceConnectionState::New
            } else if v
                == ffi::webrtc_PeerConnectionInterface_IceConnectionState_kIceConnectionChecking
            {
                IceConnectionState::Checking
            } else if v
                == ffi::webrtc_PeerConnectionInterface_IceConnectionState_kIceConnectionConnected
            {
                IceConnectionState::Connected
            } else if v
                == ffi::webrtc_PeerConnectionInterface_IceConnectionState_kIceConnectionCompleted
            {
                IceConnectionState::Completed
            } else if v
                == ffi::webrtc_PeerConnectionInterface_IceConnectionState_kIceConnectionFailed
            {
                IceConnectionState::Failed
            } else if v
                == ffi::webrtc_PeerConnectionInterface_IceConnectionState_kIceConnectionDisconnected
            {
                IceConnectionState::Disconnected
            } else if v
                == ffi::webrtc_PeerConnectionInterface_IceConnectionState_kIceConnectionClosed
            {
                IceConnectionState::Closed
            } else if v == ffi::webrtc_PeerConnectionInterface_IceConnectionState_kIceConnectionMax
            {
                IceConnectionState::Max
            } else {
                IceConnectionState::Unknown(v)
            }
        }
    }

    pub fn to_raw(self) -> i32 {
        match self {
            IceConnectionState::New => unsafe {
                ffi::webrtc_PeerConnectionInterface_IceConnectionState_kIceConnectionNew
            },
            IceConnectionState::Checking => unsafe {
                ffi::webrtc_PeerConnectionInterface_IceConnectionState_kIceConnectionChecking
            },
            IceConnectionState::Connected => unsafe {
                ffi::webrtc_PeerConnectionInterface_IceConnectionState_kIceConnectionConnected
            },
            IceConnectionState::Completed => unsafe {
                ffi::webrtc_PeerConnectionInterface_IceConnectionState_kIceConnectionCompleted
            },
            IceConnectionState::Failed => unsafe {
                ffi::webrtc_PeerConnectionInterface_IceConnectionState_kIceConnectionFailed
            },
            IceConnectionState::Disconnected => unsafe {
                ffi::webrtc_PeerConnectionInterface_IceConnectionState_kIceConnectionDisconnected
            },
            IceConnectionState::Closed => unsafe {
                ffi::webrtc_PeerConnectionInterface_IceConnectionState_kIceConnectionClosed
            },
            IceConnectionState::Max => unsafe {
                ffi::webrtc_PeerConnectionInterface_IceConnectionState_kIceConnectionMax
            },
            IceConnectionState::Unknown(v) => v,
        }
    }
}

/// IceGatheringState のラッパー。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IceGatheringState {
    New,
    Gathering,
    Complete,
    Unknown(i32),
}

impl IceGatheringState {
    pub fn from_raw(v: i32) -> Self {
        unsafe {
            if v == ffi::webrtc_PeerConnectionInterface_IceGatheringState_kIceGatheringNew {
                IceGatheringState::New
            } else if v
                == ffi::webrtc_PeerConnectionInterface_IceGatheringState_kIceGatheringGathering
            {
                IceGatheringState::Gathering
            } else if v
                == ffi::webrtc_PeerConnectionInterface_IceGatheringState_kIceGatheringComplete
            {
                IceGatheringState::Complete
            } else {
                IceGatheringState::Unknown(v)
            }
        }
    }

    pub fn to_raw(self) -> i32 {
        match self {
            IceGatheringState::New => unsafe {
                ffi::webrtc_PeerConnectionInterface_IceGatheringState_kIceGatheringNew
            },
            IceGatheringState::Gathering => unsafe {
                ffi::webrtc_PeerConnectionInterface_IceGatheringState_kIceGatheringGathering
            },
            IceGatheringState::Complete => unsafe {
                ffi::webrtc_PeerConnectionInterface_IceGatheringState_kIceGatheringComplete
            },
            IceGatheringState::Unknown(v) => v,
        }
    }
}

/// ICE candidate エラー情報。
#[derive(Debug, Clone)]
pub struct IceCandidateError {
    pub address: String,
    pub port: i32,
    pub url: String,
    pub error_code: i32,
    pub error_text: String,
}

unsafe impl Send for IceCandidateError {}

pub trait PeerConnectionObserverHandler: Send {
    #[expect(unused_variables)]
    fn on_signaling_change(&mut self, new_state: SignalingState) {}
    #[expect(unused_variables)]
    fn on_connection_change(&mut self, new_state: PeerConnectionState) {}
    #[expect(unused_variables)]
    fn on_standardized_ice_connection_change(&mut self, new_state: IceConnectionState) {}
    #[expect(unused_variables)]
    fn on_ice_gathering_change(&mut self, new_state: IceGatheringState) {}
    #[expect(unused_variables)]
    fn on_track(&mut self, transceiver: RtpTransceiver) {}
    #[expect(unused_variables)]
    fn on_remove_track(&mut self, receiver: RtpReceiver) {}
    #[expect(unused_variables)]
    fn on_ice_candidate(&mut self, candidate: IceCandidateRef<'_>) {}
    #[expect(unused_variables)]
    fn on_ice_candidate_error(&mut self, error: IceCandidateError) {}
    #[expect(unused_variables)]
    fn on_data_channel(&mut self, data_channel: DataChannel) {}
}

type PeerConnectionObserverHandlerState = HandlerState<dyn PeerConnectionObserverHandler>;

unsafe extern "C" fn observer_on_signaling_change(new_state: i32, user_data: *mut c_void) {
    assert!(!user_data.is_null());
    let state = unsafe { &mut *(user_data as *mut PeerConnectionObserverHandlerState) };
    state
        .handler
        .on_signaling_change(SignalingState::from_raw(new_state));
}

unsafe extern "C" fn observer_on_connection_change(new_state: i32, user_data: *mut c_void) {
    assert!(!user_data.is_null());
    let state = unsafe { &mut *(user_data as *mut PeerConnectionObserverHandlerState) };
    state
        .handler
        .on_connection_change(PeerConnectionState::from_raw(new_state));
}

unsafe extern "C" fn observer_on_standardized_ice_connection_change(
    new_state: i32,
    user_data: *mut c_void,
) {
    assert!(!user_data.is_null());
    let state = unsafe { &mut *(user_data as *mut PeerConnectionObserverHandlerState) };
    state
        .handler
        .on_standardized_ice_connection_change(IceConnectionState::from_raw(new_state));
}

unsafe extern "C" fn observer_on_ice_gathering_change(new_state: i32, user_data: *mut c_void) {
    assert!(!user_data.is_null());
    let state = unsafe { &mut *(user_data as *mut PeerConnectionObserverHandlerState) };
    state
        .handler
        .on_ice_gathering_change(IceGatheringState::from_raw(new_state));
}

unsafe extern "C" fn observer_on_ice_candidate_error(
    address: *const c_char,
    address_len: usize,
    port: i32,
    url: *const c_char,
    url_len: usize,
    error_code: i32,
    error_text: *const c_char,
    error_text_len: usize,
    user_data: *mut c_void,
) {
    assert!(!user_data.is_null());
    let state = unsafe { &mut *(user_data as *mut PeerConnectionObserverHandlerState) };
    let address = unsafe {
        std::str::from_utf8_unchecked(std::slice::from_raw_parts(
            address as *const u8,
            address_len,
        ))
    }
    .to_string();
    let url = unsafe {
        std::str::from_utf8_unchecked(std::slice::from_raw_parts(url as *const u8, url_len))
    }
    .to_string();
    let error_text = unsafe {
        std::str::from_utf8_unchecked(std::slice::from_raw_parts(
            error_text as *const u8,
            error_text_len,
        ))
    }
    .to_string();
    state.handler.on_ice_candidate_error(IceCandidateError {
        address,
        port,
        url,
        error_code,
        error_text,
    });
}

unsafe extern "C" fn observer_on_track(
    transceiver: *mut ffi::webrtc_RtpTransceiverInterface_refcounted,
    user_data: *mut c_void,
) {
    assert!(!user_data.is_null());
    let state = unsafe { &mut *(user_data as *mut PeerConnectionObserverHandlerState) };
    let raw_ref =
        ScopedRef::<RtpTransceiverHandle>::from_raw(expect_non_null(transceiver, "transceiver"));
    let transceiver = RtpTransceiver::from_scoped_ref(raw_ref);
    state.handler.on_track(transceiver);
}

unsafe extern "C" fn observer_on_ice_candidate(
    candidate: *const ffi::webrtc_IceCandidate,
    user_data: *mut c_void,
) {
    assert!(!user_data.is_null());
    let state = unsafe { &mut *(user_data as *mut PeerConnectionObserverHandlerState) };
    let candidate = expect_non_null_const(candidate, "candidate");
    let candidate = IceCandidateRef::from_raw(candidate);
    state.handler.on_ice_candidate(candidate);
}

unsafe extern "C" fn observer_on_remove_track(
    receiver: *mut ffi::webrtc_RtpReceiverInterface_refcounted,
    user_data: *mut c_void,
) {
    assert!(!user_data.is_null());
    let state = unsafe { &mut *(user_data as *mut PeerConnectionObserverHandlerState) };
    let raw_ref = ScopedRef::<RtpReceiverHandle>::from_raw(expect_non_null(receiver, "receiver"));
    let receiver = RtpReceiver::from_scoped_ref(raw_ref);
    state.handler.on_remove_track(receiver);
}

unsafe extern "C" fn observer_on_data_channel(
    data_channel: *mut ffi::webrtc_DataChannelInterface_refcounted,
    user_data: *mut c_void,
) {
    assert!(
        !user_data.is_null(),
        "observer_on_data_channel: user_data is null"
    );
    let state = unsafe { &mut *(user_data as *mut PeerConnectionObserverHandlerState) };
    let raw_ref =
        ScopedRef::<DataChannelHandle>::from_raw(expect_non_null(data_channel, "data_channel"));
    let data_channel = DataChannel::from_scoped_ref(raw_ref);
    state.handler.on_data_channel(data_channel);
}

unsafe extern "C" fn observer_on_destroy(user_data: *mut c_void) {
    unsafe {
        destroy_handler::<PeerConnectionObserverHandlerState>("observer_on_destroy", user_data)
    };
}

/// PeerConnectionObserver のラッパー。
pub struct PeerConnectionObserver {
    raw: NonNull<ffi::webrtc_PeerConnectionObserver>,
}

unsafe impl Send for PeerConnectionObserver {}

impl PeerConnectionObserver {
    pub fn new_with_handler(handler: Box<dyn PeerConnectionObserverHandler>) -> Self {
        let user_data = Box::into_raw(Box::new(HandlerState::new(handler))) as *mut c_void;
        let cbs = ffi::webrtc_PeerConnectionObserver_cbs {
            OnSignalingChange: Some(observer_on_signaling_change),
            OnStandardizedIceConnectionChange: Some(observer_on_standardized_ice_connection_change),
            OnConnectionChange: Some(observer_on_connection_change),
            OnIceCandidate: Some(observer_on_ice_candidate),
            OnIceCandidateError: Some(observer_on_ice_candidate_error),
            OnTrack: Some(observer_on_track),
            OnRemoveTrack: Some(observer_on_remove_track),
            OnDataChannel: Some(observer_on_data_channel),
            OnDestroy: Some(observer_on_destroy),
            OnIceGatheringChange: Some(observer_on_ice_gathering_change),
        };
        let raw = unsafe {
            create_with_handler::<PeerConnectionObserverHandlerState, _>(
                "webrtc_PeerConnectionObserver_new",
                user_data,
                |user_data| ffi::webrtc_PeerConnectionObserver_new(&cbs, user_data),
            )
        };
        Self { raw }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_PeerConnectionObserver {
        self.raw.as_ptr()
    }
}

impl Drop for PeerConnectionObserver {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_PeerConnectionObserver_delete(self.raw.as_ptr()) };
    }
}

/// PeerConnectionDependencies のラッパー。
pub struct PeerConnectionDependencies {
    raw: NonNull<ffi::webrtc_PeerConnectionDependencies>,
}

unsafe impl Send for PeerConnectionDependencies {}

impl PeerConnectionDependencies {
    pub fn new(observer: &PeerConnectionObserver) -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_PeerConnectionDependencies_new(observer.as_ptr()) },
            "webrtc_PeerConnectionDependencies_new",
        );
        Self { raw }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_PeerConnectionDependencies {
        self.raw.as_ptr()
    }

    /// TURN 用の HTTP Proxy を設定する。
    ///
    /// `network_manager` と `socket_factory` が指すオブジェクトは C++ 側の port allocator が
    /// 保持し続け、この port allocator は、生成した [PeerConnection] の network thread から使われる。
    /// そのため、これらを所有する [crate::ConnectionContext]
    /// (およびそれを保持する[crate::PeerConnectionFactory]) を、
    /// この依存関係で作る [PeerConnection] より長生きさせる必要がある。
    #[expect(clippy::too_many_arguments)]
    pub fn set_proxy(
        &mut self,
        network_manager: NetworkManagerRef<'_>,
        socket_factory: PacketSocketFactoryRef<'_>,
        proxy_host: &str,
        proxy_port: u16,
        proxy_username: &str,
        proxy_password: &str,
        proxy_agent: &str,
    ) {
        unsafe {
            ffi::webrtc_PeerConnectionDependencies_set_proxy(
                self.raw.as_ptr(),
                network_manager.as_mut_ptr(),
                socket_factory.as_mut_ptr(),
                proxy_host.as_ptr() as *const c_char,
                proxy_host.len(),
                proxy_port as i32,
                proxy_username.as_ptr() as *const c_char,
                proxy_username.len(),
                proxy_password.as_ptr() as *const c_char,
                proxy_password.len(),
                proxy_agent.as_ptr() as *const c_char,
                proxy_agent.len(),
            );
        }
    }

    pub fn set_tls_cert_verifier(&mut self, tls_cert_verifier: SSLCertificateVerifier) {
        let raw = tls_cert_verifier.into_raw();
        unsafe {
            ffi::webrtc_PeerConnectionDependencies_set_tls_cert_verifier(self.raw.as_ptr(), raw);
        }
    }
}

impl Drop for PeerConnectionDependencies {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_PeerConnectionDependencies_delete(self.raw.as_ptr()) };
    }
}

struct PeerConnectionStatsCallbackState {
    on_stats: Option<Box<dyn FnOnce(RTCStatsReport) + Send + 'static>>,
}

unsafe impl Send for PeerConnectionStatsCallbackState {}

unsafe extern "C" fn peer_connection_on_stats(
    report: *const ffi::webrtc_RTCStatsReport_refcounted,
    user_data: *mut c_void,
) {
    assert!(
        !user_data.is_null(),
        "peer_connection_on_stats: user_data is null"
    );
    let state = unsafe { &mut *(user_data as *mut PeerConnectionStatsCallbackState) };
    let report = RTCStatsReport::from_refcounted_ptr(expect_non_null_const(
        report,
        "peer_connection_on_stats (report)",
    ));
    let on_stats = state
        .on_stats
        .take()
        .expect("BUG: on_stats is already taken");
    on_stats(report);
}

unsafe extern "C" fn peer_connection_on_destroy(user_data: *mut c_void) {
    unsafe {
        destroy_handler::<PeerConnectionStatsCallbackState>("peer_connection_on_destroy", user_data)
    };
}

pub trait CreateSessionDescriptionObserverHandler: Send {
    #[expect(unused_variables)]
    fn on_success(&mut self, desc: SessionDescription) {}
    #[expect(unused_variables)]
    fn on_failure(&mut self, error: RtcError) {}
}

type CreateSessionDescriptionObserverHandlerState =
    HandlerState<dyn CreateSessionDescriptionObserverHandler>;

unsafe extern "C" fn csd_on_success(
    desc: *mut ffi::webrtc_SessionDescriptionInterface_unique,
    user_data: *mut c_void,
) {
    let state = unsafe { &mut *(user_data as *mut CreateSessionDescriptionObserverHandlerState) };
    let desc = SessionDescription::from_unique_ptr(expect_non_null(desc, "desc"));
    state.handler.on_success(desc);
}

unsafe extern "C" fn csd_on_failure(
    error: *mut ffi::webrtc_RTCError_unique,
    user_data: *mut c_void,
) {
    let state = unsafe { &mut *(user_data as *mut CreateSessionDescriptionObserverHandlerState) };
    let err = RtcError::from_unique_ptr(expect_non_null(error, "error"));
    state.handler.on_failure(err);
}

unsafe extern "C" fn csd_on_destroy(user_data: *mut c_void) {
    unsafe {
        destroy_handler::<CreateSessionDescriptionObserverHandlerState>("csd_on_destroy", user_data)
    };
}

/// CreateSessionDescriptionObserver のラッパー。
pub struct CreateSessionDescriptionObserver {
    raw: NonNull<ffi::webrtc_CreateSessionDescriptionObserver>,
}

unsafe impl Send for CreateSessionDescriptionObserver {}

impl CreateSessionDescriptionObserver {
    pub fn new_with_handler(handler: Box<dyn CreateSessionDescriptionObserverHandler>) -> Self {
        let user_data = Box::into_raw(Box::new(HandlerState::new(handler))) as *mut c_void;
        let cbs = ffi::webrtc_CreateSessionDescriptionObserver_cbs {
            OnSuccess: Some(csd_on_success),
            OnFailure: Some(csd_on_failure),
            OnDestroy: Some(csd_on_destroy),
        };
        let raw = unsafe {
            create_with_handler::<CreateSessionDescriptionObserverHandlerState, _>(
                "webrtc_CreateSessionDescriptionObserver_make_ref_counted",
                user_data,
                |user_data| {
                    ffi::webrtc_CreateSessionDescriptionObserver_make_ref_counted(&cbs, user_data)
                },
            )
        };
        Self { raw }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_CreateSessionDescriptionObserver {
        self.raw.as_ptr()
    }
}

impl Drop for CreateSessionDescriptionObserver {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_CreateSessionDescriptionObserver_Release(self.raw.as_ptr()) };
    }
}

pub trait SetLocalDescriptionObserverHandler: Send {
    #[expect(unused_variables)]
    fn on_set_local_description_complete(&mut self, error: RtcError) {}
}

type SetLocalDescriptionObserverHandlerState = HandlerState<dyn SetLocalDescriptionObserverHandler>;

unsafe extern "C" fn sld_on_complete(
    error: *mut ffi::webrtc_RTCError_unique,
    user_data: *mut c_void,
) {
    let state = unsafe { &mut *(user_data as *mut SetLocalDescriptionObserverHandlerState) };
    let err = RtcError::from_unique_ptr(expect_non_null(error, "error"));
    state.handler.on_set_local_description_complete(err);
}

unsafe extern "C" fn sld_on_destroy(user_data: *mut c_void) {
    unsafe {
        destroy_handler::<SetLocalDescriptionObserverHandlerState>("sld_on_destroy", user_data)
    };
}

/// SetLocalDescriptionObserverInterface のラッパー。
pub struct SetLocalDescriptionObserver {
    raw_ref: ScopedRef<SetLocalDescriptionObserverHandle>,
}

unsafe impl Send for SetLocalDescriptionObserver {}

impl SetLocalDescriptionObserver {
    pub fn new_with_handler(handler: Box<dyn SetLocalDescriptionObserverHandler>) -> Self {
        let user_data = Box::into_raw(Box::new(HandlerState::new(handler))) as *mut c_void;
        let cbs = ffi::webrtc_SetLocalDescriptionObserverInterface_cbs {
            OnSetLocalDescriptionComplete: Some(sld_on_complete),
            OnDestroy: Some(sld_on_destroy),
        };
        let raw = unsafe {
            create_with_handler::<SetLocalDescriptionObserverHandlerState, _>(
                "webrtc_SetLocalDescriptionObserverInterface_make_ref_counted",
                user_data,
                |user_data| {
                    ffi::webrtc_SetLocalDescriptionObserverInterface_make_ref_counted(
                        &cbs, user_data,
                    )
                },
            )
        };
        let raw_ref = ScopedRef::<SetLocalDescriptionObserverHandle>::from_raw(raw);
        Self { raw_ref }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_SetLocalDescriptionObserverInterface {
        self.raw_ref.as_ptr()
    }

    pub fn as_refcounted_ptr(
        &self,
    ) -> *mut ffi::webrtc_SetLocalDescriptionObserverInterface_refcounted {
        self.raw_ref.as_refcounted_ptr()
    }
}

pub trait SetRemoteDescriptionObserverHandler: Send {
    #[expect(unused_variables)]
    fn on_set_remote_description_complete(&mut self, error: RtcError) {}
}

type SetRemoteDescriptionObserverHandlerState =
    HandlerState<dyn SetRemoteDescriptionObserverHandler>;

unsafe extern "C" fn srd_on_complete(
    error: *mut ffi::webrtc_RTCError_unique,
    user_data: *mut c_void,
) {
    let state = unsafe { &mut *(user_data as *mut SetRemoteDescriptionObserverHandlerState) };
    let err = RtcError::from_unique_ptr(expect_non_null(error, "error"));
    state.handler.on_set_remote_description_complete(err);
}

unsafe extern "C" fn srd_on_destroy(user_data: *mut c_void) {
    unsafe {
        destroy_handler::<SetRemoteDescriptionObserverHandlerState>("srd_on_destroy", user_data)
    };
}

/// SetRemoteDescriptionObserverInterface のラッパー。
pub struct SetRemoteDescriptionObserver {
    raw_ref: ScopedRef<SetRemoteDescriptionObserverHandle>,
}

unsafe impl Send for SetRemoteDescriptionObserver {}

impl SetRemoteDescriptionObserver {
    pub fn new_with_handler(handler: Box<dyn SetRemoteDescriptionObserverHandler>) -> Self {
        let user_data = Box::into_raw(Box::new(HandlerState::new(handler))) as *mut c_void;
        let cbs = ffi::webrtc_SetRemoteDescriptionObserverInterface_cbs {
            OnSetRemoteDescriptionComplete: Some(srd_on_complete),
            OnDestroy: Some(srd_on_destroy),
        };
        let raw = unsafe {
            create_with_handler::<SetRemoteDescriptionObserverHandlerState, _>(
                "webrtc_SetRemoteDescriptionObserverInterface_make_ref_counted",
                user_data,
                |user_data| {
                    ffi::webrtc_SetRemoteDescriptionObserverInterface_make_ref_counted(
                        &cbs, user_data,
                    )
                },
            )
        };
        let raw_ref = ScopedRef::<SetRemoteDescriptionObserverHandle>::from_raw(raw);
        Self { raw_ref }
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_SetRemoteDescriptionObserverInterface {
        self.raw_ref.as_ptr()
    }

    pub fn as_refcounted_ptr(
        &self,
    ) -> *mut ffi::webrtc_SetRemoteDescriptionObserverInterface_refcounted {
        self.raw_ref.as_refcounted_ptr()
    }
}

/// PeerConnectionInterface のラッパー。
pub struct PeerConnection {
    raw_ref: ScopedRef<PeerConnectionHandle>,
}

unsafe impl Send for PeerConnection {}

// SAFETY: PeerConnectionInterface の実体はシーケンシャルにする Proxy 経由で
// アクセスするためスレッドセーフに使用できる。
// ref: https://source.chromium.org/chromium/chromium/src/+/main:third_party/webrtc/pc/peer_connection_proxy.h;l=56-204;drc=ef55be496e45889ace33ace4b05094ca19cb499b
unsafe impl Sync for PeerConnection {}

impl PeerConnection {
    /// PeerConnection を生成する。
    ///
    /// `deps` に渡した observer は、`PeerConnection::close` を呼ぶまで drop してはならない。
    pub fn create(
        factory: &PeerConnectionFactory,
        config: &PeerConnectionRtcConfiguration,
        deps: PeerConnectionDependencies,
    ) -> Result<Self> {
        let out = call_with_out_and_error(
            "webrtc_PeerConnectionFactoryInterface_CreatePeerConnectionOrError",
            |out_pc, out_error| unsafe {
                ffi::webrtc_PeerConnectionFactoryInterface_CreatePeerConnectionOrError(
                    factory.as_ptr(),
                    config.as_ptr(),
                    deps.as_ptr(),
                    out_pc,
                    out_error,
                );
            },
            |err| RtcError::from_unique_ptr(err).into(),
        )?;
        let raw_ref = ScopedRef::<PeerConnectionHandle>::from_raw(out);
        Ok(Self { raw_ref })
    }

    pub fn create_offer(
        &self,
        observer: &mut CreateSessionDescriptionObserver,
        options: &PeerConnectionOfferAnswerOptions,
    ) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_CreateOffer(
                self.raw_ref.as_ptr(),
                observer.as_ptr(),
                options.as_ptr(),
            )
        };
    }

    pub fn create_answer(
        &self,
        observer: &mut CreateSessionDescriptionObserver,
        options: &PeerConnectionOfferAnswerOptions,
    ) {
        unsafe {
            ffi::webrtc_PeerConnectionInterface_CreateAnswer(
                self.raw_ref.as_ptr(),
                observer.as_ptr(),
                options.as_ptr(),
            )
        };
    }

    pub fn set_local_description(
        &self,
        desc: SessionDescription,
        observer: &SetLocalDescriptionObserver,
    ) {
        let raw_desc = desc.into_raw();
        unsafe {
            ffi::webrtc_PeerConnectionInterface_SetLocalDescription(
                self.raw_ref.as_ptr(),
                raw_desc,
                observer.as_refcounted_ptr(),
            )
        };
    }

    pub fn set_remote_description(
        &self,
        desc: SessionDescription,
        observer: &SetRemoteDescriptionObserver,
    ) {
        let raw_desc = desc.into_raw();
        unsafe {
            ffi::webrtc_PeerConnectionInterface_SetRemoteDescription(
                self.raw_ref.as_ptr(),
                raw_desc,
                observer.as_refcounted_ptr(),
            )
        };
    }

    pub fn add_ice_candidate(&self, candidate: &IceCandidate) -> Result<()> {
        let ok = unsafe {
            ffi::webrtc_PeerConnectionInterface_AddIceCandidate(
                self.raw_ref.as_ptr(),
                candidate.as_ptr(),
            )
        };
        if ok == 0 {
            return Err(Error::InvalidIceCandidate);
        }
        Ok(())
    }

    pub fn set_configuration(&self, config: &PeerConnectionRtcConfiguration) -> Result<()> {
        call_with_void_and_error(
            |out_error| unsafe {
                ffi::webrtc_PeerConnectionInterface_SetConfiguration(
                    self.raw_ref.as_ptr(),
                    config.as_ptr(),
                    out_error,
                );
            },
            |err| RtcError::from_unique_ptr(err).into(),
        )
    }

    pub fn create_data_channel(&self, label: &str, init: &DataChannelInit) -> Result<DataChannel> {
        let out = call_with_out_and_error(
            "webrtc_PeerConnectionInterface_CreateDataChannelOrError",
            |out_dc, out_error| unsafe {
                ffi::webrtc_PeerConnectionInterface_CreateDataChannelOrError(
                    self.raw_ref.as_ptr(),
                    label.as_ptr() as *const _,
                    label.len(),
                    init.as_ptr(),
                    out_dc,
                    out_error,
                );
            },
            |err| RtcError::from_unique_ptr(err).into(),
        )?;
        let raw_ref = ScopedRef::<DataChannelHandle>::from_raw(out);
        Ok(DataChannel::from_scoped_ref(raw_ref))
    }

    pub fn add_transceiver(
        &self,
        media_type: MediaType,
        init: &RtpTransceiverInit,
    ) -> Result<RtpTransceiver> {
        let out = call_with_out_and_error(
            "webrtc_PeerConnectionInterface_AddTransceiver",
            |out_transceiver, out_error| unsafe {
                ffi::webrtc_PeerConnectionInterface_AddTransceiver(
                    self.raw_ref.as_ptr(),
                    media_type.to_raw(),
                    init.as_ptr(),
                    out_transceiver,
                    out_error,
                );
            },
            |err| RtcError::from_unique_ptr(err).into(),
        )?;
        let raw_ref = ScopedRef::<RtpTransceiverHandle>::from_raw(out);
        Ok(RtpTransceiver::from_scoped_ref(raw_ref))
    }

    pub fn add_transceiver_with_track(
        &self,
        track: &VideoTrack,
        init: &RtpTransceiverInit,
    ) -> Result<RtpTransceiver> {
        let out = call_with_out_and_error(
            "webrtc_PeerConnectionInterface_AddTransceiverWithTrack",
            |out_transceiver, out_error| unsafe {
                ffi::webrtc_PeerConnectionInterface_AddTransceiverWithTrack(
                    self.raw_ref.as_ptr(),
                    track.as_refcounted_ptr(),
                    init.as_ptr(),
                    out_transceiver,
                    out_error,
                );
            },
            |err| RtcError::from_unique_ptr(err).into(),
        )?;
        let raw_ref = ScopedRef::<RtpTransceiverHandle>::from_raw(out);
        Ok(RtpTransceiver::from_scoped_ref(raw_ref))
    }

    pub fn add_track(
        &self,
        track: &MediaStreamTrack,
        stream_ids: &StringVector,
    ) -> Result<RtpSender> {
        let out = call_with_out_and_error(
            "webrtc_PeerConnectionInterface_AddTrack",
            |out_sender, out_error| unsafe {
                ffi::webrtc_PeerConnectionInterface_AddTrack(
                    self.raw_ref.as_ptr(),
                    track.as_refcounted_ptr(),
                    stream_ids.as_ptr(),
                    out_sender,
                    out_error,
                );
            },
            |err| RtcError::from_unique_ptr(err).into(),
        )?;
        let raw_ref = ScopedRef::<RtpSenderHandle>::from_raw(out);
        Ok(RtpSender::from_scoped_ref(raw_ref))
    }

    pub fn remove_track(&self, sender: &RtpSender) -> Result<()> {
        call_with_void_and_error(
            |out_error| unsafe {
                ffi::webrtc_PeerConnectionInterface_RemoveTrackOrError(
                    self.raw_ref.as_ptr(),
                    sender.as_refcounted_ptr(),
                    out_error,
                );
            },
            |err| RtcError::from_unique_ptr(err).into(),
        )
    }

    pub fn get_stats<F>(&self, on_stats: F)
    where
        F: FnOnce(RTCStatsReport) + Send + 'static,
    {
        let state = Box::new(PeerConnectionStatsCallbackState {
            on_stats: Some(Box::new(on_stats)),
        });
        let mut cbs = ffi::webrtc_RTCStatsCollectorCallback_cbs {
            OnStatsDelivered: Some(peer_connection_on_stats),
            OnDestroy: Some(peer_connection_on_destroy),
        };
        let user_data = Box::into_raw(state) as *mut c_void;
        unsafe {
            ffi::webrtc_PeerConnectionInterface_GetStats(self.raw_ref.as_ptr(), &mut cbs, user_data)
        };
    }

    /// PeerConnection を閉じる。
    ///
    /// 全メディアの終了、トランスポートの切断、リソースの解放を行う不可逆な操作。
    /// この呼び出し後、PeerConnectionObserver のコールバックは呼ばれなくなる。
    pub fn close(&self) {
        unsafe { ffi::webrtc_PeerConnectionInterface_Close(self.raw_ref.as_ptr()) };
    }

    /// mid に対応する DtlsTransport を取得する。
    pub fn lookup_dtls_transport_by_mid(&self, mid: &str) -> Option<DtlsTransport> {
        let ptr = unsafe {
            ffi::webrtc_PeerConnectionInterface_LookupDtlsTransportByMid(
                self.raw_ref.as_ptr(),
                mid.as_ptr() as *const _,
                mid.len(),
            )
        };
        NonNull::new(ptr).map(|p| {
            let raw_ref = ScopedRef::<DtlsTransportHandle>::from_raw(p);
            DtlsTransport::from_scoped_ref(raw_ref)
        })
    }

    pub fn as_ptr(&self) -> *mut ffi::webrtc_PeerConnectionInterface {
        self.raw_ref.as_ptr()
    }
}

impl Clone for PeerConnection {
    fn clone(&self) -> Self {
        Self {
            raw_ref: ScopedRef::clone(&self.raw_ref),
        }
    }
}
