use super::video_codec_common::{VideoCodecType, VideoFrameType, VideoRotation};
use super::video_codec_specifics::{
    RTPVideoHeaderCodecSpecifics, RTPVideoHeaderH264, RTPVideoHeaderVP8, RTPVideoHeaderVP9,
};
use crate::helper::handler::{create_with_handler, destroy_handler};
use crate::helper::non_null::{expect_non_null, expect_non_null_const};
use crate::helper::optional::{
    get_optional_ptr, get_optional_scalar, get_optional_slice, set_optional_scalar,
    set_optional_slice,
};
use crate::helper::ref_count::{FrameTransformerHandle, TransformedFrameCallbackHandle};
use crate::{CxxString, Result, ScopedRef, ffi};
use std::cell::RefCell;
use std::collections::HashMap;
use std::os::raw::c_void;
use std::ptr::NonNull;

/// ビデオコンテンツ種別を表す。
///
/// libwebrtc の `VideoContentType` に対応する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoContentType {
    /// 未指定。
    Unspecified,
    /// スクリーン共有。
    Screenshare,
    Unknown(i32),
}

impl VideoContentType {
    pub fn from_raw(value: i32) -> Self {
        if value == unsafe { ffi::webrtc_VideoContentType_UNSPECIFIED } {
            Self::Unspecified
        } else if value == unsafe { ffi::webrtc_VideoContentType_SCREENSHARE } {
            Self::Screenshare
        } else {
            Self::Unknown(value)
        }
    }

    pub fn to_raw(self) -> i32 {
        match self {
            Self::Unspecified => unsafe { ffi::webrtc_VideoContentType_UNSPECIFIED },
            Self::Screenshare => unsafe { ffi::webrtc_VideoContentType_SCREENSHARE },
            Self::Unknown(v) => v,
        }
    }
}

/// デコードターゲットへの依存種別を表す。
///
/// libwebrtc の `DecodeTargetIndication` に対応する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeTargetIndication {
    /// このデコードターゲットには存在しない。
    NotPresent,
    /// 破棄可能。
    Discardable,
    /// 切替可能。
    Switch,
    /// 必須。
    Required,
    Unknown(i32),
}

impl DecodeTargetIndication {
    pub fn from_raw(value: i32) -> Self {
        if value == unsafe { ffi::webrtc_DecodeTargetIndication_NotPresent } {
            Self::NotPresent
        } else if value == unsafe { ffi::webrtc_DecodeTargetIndication_Discardable } {
            Self::Discardable
        } else if value == unsafe { ffi::webrtc_DecodeTargetIndication_Switch } {
            Self::Switch
        } else if value == unsafe { ffi::webrtc_DecodeTargetIndication_Required } {
            Self::Required
        } else {
            Self::Unknown(value)
        }
    }

    pub fn to_raw(self) -> i32 {
        match self {
            Self::NotPresent => unsafe { ffi::webrtc_DecodeTargetIndication_NotPresent },
            Self::Discardable => unsafe { ffi::webrtc_DecodeTargetIndication_Discardable },
            Self::Switch => unsafe { ffi::webrtc_DecodeTargetIndication_Switch },
            Self::Required => unsafe { ffi::webrtc_DecodeTargetIndication_Required },
            Self::Unknown(v) => v,
        }
    }
}

/// RTP timestamp の種別を表す。
///
/// libwebrtc の `RtpTimestampInfo` (std::variant<RtpTimestampWithOffset,
/// RtpTimestampWithoutOffset>) に対応する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RtpTimestampInfo {
    /// 完全な RTP timestamp が既知の場合。
    WithOffset(u32),
    /// RTP timestamp のオフセットが不明な場合。
    WithoutOffset(u32),
}

/// フレームの方向を表す。
///
/// libwebrtc の `TransformableFrameInterface::Direction` に対応する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformableFrameDirection {
    /// 方向が不明。
    Unknown,
    /// 受信側のフレーム。
    Receiver,
    /// 送信側のフレーム。
    Sender,
    /// libwebrtc の `TransformableFrameInterface::Direction` に定義されていない値。
    Other(i32),
}

impl TransformableFrameDirection {
    pub fn from_raw(value: i32) -> Self {
        if value == unsafe { ffi::webrtc_TransformableFrameInterface_Direction_kUnknown } {
            Self::Unknown
        } else if value == unsafe { ffi::webrtc_TransformableFrameInterface_Direction_kReceiver } {
            Self::Receiver
        } else if value == unsafe { ffi::webrtc_TransformableFrameInterface_Direction_kSender } {
            Self::Sender
        } else {
            Self::Other(value)
        }
    }

    pub fn to_raw(self) -> i32 {
        match self {
            Self::Unknown => unsafe { ffi::webrtc_TransformableFrameInterface_Direction_kUnknown },
            Self::Receiver => unsafe {
                ffi::webrtc_TransformableFrameInterface_Direction_kReceiver
            },
            Self::Sender => unsafe { ffi::webrtc_TransformableFrameInterface_Direction_kSender },
            Self::Other(value) => value,
        }
    }
}

/// 音声フレームの種別を表す。
///
/// libwebrtc の `TransformableAudioFrameInterface::FrameType` に対応する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformableAudioFrameType {
    /// データを持たないフレーム。
    Empty,
    /// 音声フレーム。
    Speech,
    /// 無音フレーム (comfort noise)。
    ComfortNoise,
    /// libwebrtc の `TransformableAudioFrameInterface::FrameType` に定義されていない値。
    Unknown(i32),
}

impl TransformableAudioFrameType {
    pub fn from_raw(value: i32) -> Self {
        if value == unsafe { ffi::webrtc_TransformableAudioFrameInterface_FrameType_kEmptyFrame } {
            Self::Empty
        } else if value
            == unsafe { ffi::webrtc_TransformableAudioFrameInterface_FrameType_kAudioFrameSpeech }
        {
            Self::Speech
        } else if value
            == unsafe { ffi::webrtc_TransformableAudioFrameInterface_FrameType_kAudioFrameCN }
        {
            Self::ComfortNoise
        } else {
            Self::Unknown(value)
        }
    }

    pub fn to_raw(self) -> i32 {
        match self {
            Self::Empty => unsafe {
                ffi::webrtc_TransformableAudioFrameInterface_FrameType_kEmptyFrame
            },
            Self::Speech => unsafe {
                ffi::webrtc_TransformableAudioFrameInterface_FrameType_kAudioFrameSpeech
            },
            Self::ComfortNoise => unsafe {
                ffi::webrtc_TransformableAudioFrameInterface_FrameType_kAudioFrameCN
            },
            Self::Unknown(value) => value,
        }
    }
}

/// エンコード済みフレームの変換処理を実装するトレイト。
///
/// [FrameTransformer::new_with_handler] に渡し、送信時はエンコーダーと
/// パケタイザーの間、受信時はデパケタイザーとデコーダーの間で
/// エンコード済みフレームを加工できる。[FrameTransformerHandler::transform] は
/// libwebrtc の呼び出しスレッド上で実行される。重い処理を行う場合は、
/// `frame` と [TransformedFrameDelivery] を別スレッドへ移し、そのスレッドから
/// [TransformedFrameDelivery::send] を呼ぶ。
///
/// `transform` は同時に呼ばれない。1 つのハンドラには、1 エンドポイント内の
/// 複数 SSRC (simulcast) のフレームが渡される。
pub trait FrameTransformerHandler: Send {
    /// エンコード済みフレームを変換する。
    ///
    /// `frame` は所有権を持って渡され、データは [TransformableFrame::data] で
    /// 取得し [TransformableFrame::set_data] で書き換える。
    /// `delivery` はこのフレームの配送先に対応し、変換後フレームは
    /// [TransformedFrameDelivery::send] で配送する。
    ///
    /// 配送先が登録されていないフレームはこのメソッドを呼ばずに破棄される。
    fn transform(&self, frame: TransformableFrame, delivery: TransformedFrameDelivery);
}

/// 変換後フレームを配送するためのハンドル。
///
/// [FrameTransformerHandler::transform] に渡され、変換後フレームを libwebrtc へ
/// 配送するために使う。
///
/// このハンドルは [FrameTransformer] の生存期間中だけ利用すること。
/// [FrameTransformer] を破棄した後に [TransformedFrameDelivery::send] を
/// 呼ぶと未定義動作になる。
#[derive(Clone)]
pub struct TransformedFrameDelivery {
    raw_ref: ScopedRef<TransformedFrameCallbackHandle>,
}

// libwebrtc の TransformedFrameCallback の実装は、OnTransformedFrame が任意の
// スレッドから呼ばれることを前提にしており、StartShortCircuiting /
// StopShortCircuiting もロックまたはタスクキューで同期している。
// 参照カウントは make_ref_counted が生成する RefCountedObject が std::atomic で
// 操作するため、ハンドルを複数スレッドで共有できる。
unsafe impl Send for TransformedFrameDelivery {}
unsafe impl Sync for TransformedFrameDelivery {}

impl TransformedFrameDelivery {
    /// 変換後フレームを配送する。
    pub fn send(&self, frame: TransformableFrame) {
        unsafe {
            ffi::webrtc_TransformedFrameCallback_OnTransformedFrame(
                self.raw_ref.as_ptr(),
                frame.into_raw_unique(),
            )
        };
    }

    /// 以降のフレームで [FrameTransformerHandler::transform] を経由せずに
    /// 配送するよう要求する。
    ///
    /// 要求は非同期に反映されるため、呼び出し直後も
    /// [FrameTransformerHandler::transform] が呼ばれるフレームがあり得る。
    /// すでに [FrameTransformerHandler::transform] に渡されたフレームは省略されない。
    pub fn start_short_circuiting(&self) {
        unsafe { ffi::webrtc_TransformedFrameCallback_StartShortCircuiting(self.raw_ref.as_ptr()) };
    }

    /// [TransformedFrameDelivery::start_short_circuiting] による要求を取り消す。
    ///
    /// 取り消し後は再び [FrameTransformerHandler::transform] を経由する。
    /// 取り消しの時点ですでに処理中のフレームは、変換を経由せずに
    /// 配送されることがある。
    pub fn stop_short_circuiting(&self) {
        unsafe { ffi::webrtc_TransformedFrameCallback_StopShortCircuiting(self.raw_ref.as_ptr()) };
    }
}

/// 登録された TransformedFrameCallback の集合。
struct FrameTransformerCallbacks {
    /// ssrc ごとに登録された delegate。
    sink_callbacks: HashMap<u32, ScopedRef<TransformedFrameCallbackHandle>>,
    /// ssrc 非対応の単一 delegate。
    callback: Option<ScopedRef<TransformedFrameCallbackHandle>>,
}

impl FrameTransformerCallbacks {
    fn new() -> Self {
        Self {
            sink_callbacks: HashMap::new(),
            callback: None,
        }
    }
}

struct FrameTransformerHandlerState {
    handler: Box<dyn FrameTransformerHandler>,
    // callbacks は 1 エンドポイントのタスクキュー上で直列にしかアクセスされないため、
    // RefCell で内部可変性を持たせる。
    callbacks: RefCell<FrameTransformerCallbacks>,
}

// C++ 側は state を生ポインタで保持し、1 エンドポイントのタスクキュー上で
// transform とコールバックの登録・解除を直列に実行する。handler は Send であり、
// callbacks は直列にしかアクセスされない。transform に渡す配送ハンドルは
// コールバックの参照だけを保持するため、別スレッドから配送しても callbacks には
// アクセスしない。ScopedRef が操作する webrtc の参照カウントはアトミックで
// スレッドセーフであるため、state を別スレッドへ移動しても安全。
unsafe impl Send for FrameTransformerHandlerState {}

unsafe extern "C" fn frame_transformer_transform(
    frame: *mut ffi::webrtc_TransformableFrameInterface_unique,
    user_data: *mut c_void,
) {
    assert!(
        !user_data.is_null(),
        "frame_transformer_transform: user_data is null"
    );
    // frame の所有権は C++ 側から引き継いでいる (unique_ptr を release 済み)。
    let state = unsafe { &*(user_data as *const FrameTransformerHandlerState) };
    let frame = unsafe { TransformableFrame::from_unique_ptr(expect_non_null(frame, "frame")) };
    let ssrc = frame.ssrc();
    // 配送先コールバックの取得だけを借用の範囲に収め、handler の呼び出し中は
    // callbacks を借用しない。
    let callback = {
        let callbacks = state.callbacks.borrow();
        callbacks
            .sink_callbacks
            .get(&ssrc)
            .cloned()
            .or_else(|| callbacks.callback.clone())
    };
    let Some(callback) = callback else {
        // 配送先のコールバックが未登録の場合は、transform を呼ばずにフレームを破棄する。
        return;
    };
    state
        .handler
        .transform(frame, TransformedFrameDelivery { raw_ref: callback });
}

unsafe extern "C" fn frame_transformer_register_transformed_frame_callback(
    callback: *mut ffi::webrtc_TransformedFrameCallback_refcounted,
    user_data: *mut c_void,
) {
    assert!(
        !user_data.is_null(),
        "frame_transformer_register_transformed_frame_callback: user_data is null"
    );
    let state = unsafe { &*(user_data as *const FrameTransformerHandlerState) };
    let callback = expect_non_null(callback, "callback");
    let callback = ScopedRef::<TransformedFrameCallbackHandle>::from_raw(callback);
    let mut callbacks = state.callbacks.borrow_mut();
    callbacks.callback = Some(callback);
}

unsafe extern "C" fn frame_transformer_register_transformed_frame_sink_callback(
    callback: *mut ffi::webrtc_TransformedFrameCallback_refcounted,
    ssrc: u32,
    user_data: *mut c_void,
) {
    assert!(
        !user_data.is_null(),
        "frame_transformer_register_transformed_frame_sink_callback: user_data is null"
    );
    let state = unsafe { &*(user_data as *const FrameTransformerHandlerState) };
    let callback = expect_non_null(callback, "callback");
    let callback = ScopedRef::<TransformedFrameCallbackHandle>::from_raw(callback);
    let mut callbacks = state.callbacks.borrow_mut();
    callbacks.sink_callbacks.insert(ssrc, callback);
}

unsafe extern "C" fn frame_transformer_unregister_transformed_frame_callback(
    user_data: *mut c_void,
) {
    assert!(
        !user_data.is_null(),
        "frame_transformer_unregister_transformed_frame_callback: user_data is null"
    );
    let state = unsafe { &*(user_data as *const FrameTransformerHandlerState) };
    let mut callbacks = state.callbacks.borrow_mut();
    callbacks.callback = None;
}

unsafe extern "C" fn frame_transformer_unregister_transformed_frame_sink_callback(
    ssrc: u32,
    user_data: *mut c_void,
) {
    assert!(
        !user_data.is_null(),
        "frame_transformer_unregister_transformed_frame_sink_callback: user_data is null"
    );
    let state = unsafe { &*(user_data as *const FrameTransformerHandlerState) };
    let mut callbacks = state.callbacks.borrow_mut();
    callbacks.sink_callbacks.remove(&ssrc);
}

unsafe extern "C" fn frame_transformer_on_destroy(user_data: *mut c_void) {
    unsafe {
        destroy_handler::<FrameTransformerHandlerState>("frame_transformer_on_destroy", user_data)
    };
}

/// webrtc::FrameTransformerInterface のラッパー。
///
/// エンコード済みフレームを [FrameTransformerHandler] で変換して
/// libwebrtc へ返す。生成したフレーム変換は
/// [crate::RtpSender::set_frame_transformer] または [crate::RtpReceiver::set_frame_transformer]
/// で適用する。
///
/// 1 エンドポイント内の複数 SSRC (simulcast) は同じ [FrameTransformer] が扱う。
pub struct FrameTransformer {
    raw_ref: ScopedRef<FrameTransformerHandle>,
}

unsafe impl Send for FrameTransformer {}

impl FrameTransformer {
    /// [FrameTransformerHandler] を実行する FrameTransformer を生成する。
    pub fn new_with_handler(handler: Box<dyn FrameTransformerHandler>) -> Self {
        let user_data = Box::into_raw(Box::new(FrameTransformerHandlerState {
            handler,
            callbacks: RefCell::new(FrameTransformerCallbacks::new()),
        })) as *mut c_void;
        let cbs = ffi::webrtc_FrameTransformerInterface_cbs {
            Transform: Some(frame_transformer_transform),
            RegisterTransformedFrameCallback: Some(
                frame_transformer_register_transformed_frame_callback,
            ),
            RegisterTransformedFrameSinkCallback: Some(
                frame_transformer_register_transformed_frame_sink_callback,
            ),
            UnregisterTransformedFrameCallback: Some(
                frame_transformer_unregister_transformed_frame_callback,
            ),
            UnregisterTransformedFrameSinkCallback: Some(
                frame_transformer_unregister_transformed_frame_sink_callback,
            ),
            OnDestroy: Some(frame_transformer_on_destroy),
        };
        let raw = unsafe {
            create_with_handler::<FrameTransformerHandlerState, _>(
                "webrtc_FrameTransformerInterface_new",
                user_data,
                |user_data| ffi::webrtc_FrameTransformerInterface_new(&cbs, user_data),
            )
        };
        let raw_ref = ScopedRef::<FrameTransformerHandle>::from_raw(raw);
        Self { raw_ref }
    }

    pub fn as_refcounted_ptr(&self) -> *mut ffi::webrtc_FrameTransformerInterface_refcounted {
        self.raw_ref.as_refcounted_ptr()
    }
}

/// webrtc::TransformableFrameInterface の所有ラッパー。
///
/// エンコード済みフレームの所有権 (unique_ptr) を保持する。
/// [FrameTransformerHandler] の `transform` に渡される。
///
/// 音声フレームは [TransformableAudioFrame] へ、映像フレームは
/// [TransformableVideoFrame] へ [TryFrom] で変換できる。
pub struct TransformableFrame {
    raw_unique: NonNull<ffi::webrtc_TransformableFrameInterface_unique>,
}

unsafe impl Send for TransformableFrame {}

impl TransformableFrame {
    /// # Safety
    /// `raw_unique` は有効な `webrtc_TransformableFrameInterface_unique` を指し、
    /// 呼び出し元が所有権を持っている必要があります。
    unsafe fn from_unique_ptr(
        raw_unique: NonNull<ffi::webrtc_TransformableFrameInterface_unique>,
    ) -> Self {
        Self { raw_unique }
    }

    fn as_ptr(&self) -> *const ffi::webrtc_TransformableFrameInterface {
        unsafe { ffi::webrtc_TransformableFrameInterface_unique_get(self.raw_unique.as_ptr()) }
    }

    fn as_mut_ptr(&mut self) -> *mut ffi::webrtc_TransformableFrameInterface {
        unsafe { ffi::webrtc_TransformableFrameInterface_unique_get(self.raw_unique.as_ptr()) }
    }

    fn into_raw_unique(self) -> *mut ffi::webrtc_TransformableFrameInterface_unique {
        let ptr = self.raw_unique.as_ptr();
        std::mem::forget(self);
        ptr
    }

    /// フレームのペイロードデータを返す。
    ///
    /// 返されたスライスは次の非 const メソッド呼び出しまで有効なため、
    /// 借用の範囲内でのみ利用すること。
    pub fn data(&self) -> &[u8] {
        let mut data: *const u8 = std::ptr::null();
        let mut len = 0;
        unsafe {
            ffi::webrtc_TransformableFrameInterface_GetData(self.as_ptr(), &mut data, &mut len)
        };
        if len == 0 {
            return &[];
        }
        // ライフタイムは &self に束縛され、次の非 const メソッド呼び出しを
        // 借用規則で防止する。
        unsafe { std::slice::from_raw_parts(data, len) }
    }

    /// フレームのペイロードデータを書き換える。
    pub fn set_data(&mut self, data: &[u8]) {
        unsafe {
            ffi::webrtc_TransformableFrameInterface_SetData(
                self.as_mut_ptr(),
                data.as_ptr(),
                data.len(),
            )
        };
    }

    /// ペイロードタイプを返す。
    pub fn payload_type(&self) -> u8 {
        unsafe { ffi::webrtc_TransformableFrameInterface_GetPayloadType(self.as_ptr()) }
    }

    /// ペイロードタイプを変更できるかどうかを返す。
    pub fn can_set_payload_type(&self) -> bool {
        unsafe { ffi::webrtc_TransformableFrameInterface_CanSetPayloadType(self.as_ptr()) != 0 }
    }

    /// ペイロードタイプを設定する。
    pub fn set_payload_type(&mut self, payload_type: u8) {
        unsafe {
            ffi::webrtc_TransformableFrameInterface_SetPayloadType(self.as_mut_ptr(), payload_type)
        };
    }

    /// このフレームの SSRC を返す。
    pub fn ssrc(&self) -> u32 {
        unsafe { ffi::webrtc_TransformableFrameInterface_GetSsrc(self.as_ptr()) }
    }

    /// RTP timestamp を返す。
    ///
    /// libwebrtc の `GetTimestamp` は deprecated のため、
    /// オフセットの有無を区別できる `GetRtpTimestampInfo` を使用する。
    pub fn rtp_timestamp_info(&self) -> RtpTimestampInfo {
        let raw_unique = expect_non_null(
            unsafe { ffi::webrtc_TransformableFrameInterface_GetRtpTimestampInfo(self.as_ptr()) },
            "webrtc_TransformableFrameInterface_GetRtpTimestampInfo",
        );
        let raw = unsafe { ffi::webrtc_RtpTimestampInfo_unique_get(raw_unique.as_ptr()) };
        let raw = expect_non_null(raw, "webrtc_RtpTimestampInfo_unique_get");
        let index = unsafe { ffi::webrtc_RtpTimestampInfo_index(raw.as_ptr()) };
        let value = if index == 0 {
            let alt =
                unsafe { ffi::webrtc_RtpTimestampInfo_get_RtpTimestampWithOffset(raw.as_ptr()) };
            let alt = NonNull::new(alt).expect(
                "BUG: the accessor returned null although the index is RtpTimestampWithOffset",
            );
            unsafe { ffi::webrtc_RtpTimestampWithOffset_get_value(alt.as_ptr()) }
        } else {
            let alt =
                unsafe { ffi::webrtc_RtpTimestampInfo_get_RtpTimestampWithoutOffset(raw.as_ptr()) };
            let alt = NonNull::new(alt).expect(
                "BUG: the accessor returned null although the index is RtpTimestampWithoutOffset",
            );
            unsafe { ffi::webrtc_RtpTimestampWithoutOffset_get_value(alt.as_ptr()) }
        };
        unsafe { ffi::webrtc_RtpTimestampInfo_unique_delete(raw_unique.as_ptr()) };
        if index == 0 {
            RtpTimestampInfo::WithOffset(value)
        } else {
            RtpTimestampInfo::WithoutOffset(value)
        }
    }

    /// RTP timestamp を設定する。
    pub fn set_rtp_timestamp(&mut self, rtp_timestamp_with_offset: u32) {
        unsafe {
            ffi::webrtc_TransformableFrameInterface_SetRTPTimestamp(
                self.as_mut_ptr(),
                rtp_timestamp_with_offset,
            )
        };
    }

    /// フレームの方向を返す。
    pub fn direction(&self) -> TransformableFrameDirection {
        let value = unsafe { ffi::webrtc_TransformableFrameInterface_GetDirection(self.as_ptr()) };
        TransformableFrameDirection::from_raw(value)
    }

    /// フレームの MIME type を返す。
    ///
    /// 例: `"video/VP8"`。
    pub fn mime_type(&self) -> Result<String> {
        let ptr = unsafe { ffi::webrtc_TransformableFrameInterface_GetMimeType(self.as_ptr()) };
        let raw = expect_non_null(ptr, "webrtc_TransformableFrameInterface_GetMimeType");
        CxxString::from_unique(raw).to_string()
    }

    /// パケットがネットワークで最初に観測されたタイムスタンプ (マイクロ秒) を返す。
    ///
    /// 受信フレームでのみ定義される。
    pub fn receive_time(&self) -> Option<i64> {
        get_optional_scalar(|has, timestamp_us| unsafe {
            ffi::webrtc_TransformableFrameInterface_ReceiveTime(self.as_ptr(), has, timestamp_us)
        })
    }

    /// プレゼンテーション用のタイムスタンプ (マイクロ秒) を返す。
    ///
    /// deprecated の `GetCaptureTimeIdentifier` の後継。
    pub fn presentation_timestamp(&self) -> Option<i64> {
        get_optional_scalar(|has, timestamp_us| unsafe {
            ffi::webrtc_TransformableFrameInterface_GetPresentationTimestamp(
                self.as_ptr(),
                has,
                timestamp_us,
            )
        })
    }

    /// キャプチャシステム内でフレームがキャプチャされた時刻 (マイクロ秒) を返す。
    pub fn capture_time(&self) -> Option<i64> {
        get_optional_scalar(|has, timestamp_us| unsafe {
            ffi::webrtc_TransformableFrameInterface_CaptureTime(self.as_ptr(), has, timestamp_us)
        })
    }

    /// キャプチャ時間を変更できるかどうかを返す。
    pub fn can_set_capture_time(&self) -> bool {
        unsafe { ffi::webrtc_TransformableFrameInterface_CanSetCaptureTime(self.as_ptr()) != 0 }
    }

    /// キャプチャシステム内でフレームがキャプチャされた時刻 (マイクロ秒) を設定する。
    ///
    /// `None` を指定するとキャプチャ時間を未設定にする。
    pub fn set_capture_time(&mut self, capture_time: Option<i64>) {
        set_optional_scalar(capture_time, |has, timestamp_us| unsafe {
            ffi::webrtc_TransformableFrameInterface_SetCaptureTime(
                self.as_mut_ptr(),
                has,
                timestamp_us,
            )
        });
    }

    /// 送信側システムとキャプチャ側システムのクロックオフセット (マイクロ秒) を返す。
    ///
    /// absolute capture timestamp ヘッダー拡張が有効な場合のみ利用できる。
    pub fn sender_capture_time_offset(&self) -> Option<i64> {
        get_optional_scalar(|has, delta_us| unsafe {
            ffi::webrtc_TransformableFrameInterface_SenderCaptureTimeOffset(
                self.as_ptr(),
                has,
                delta_us,
            )
        })
    }
}

impl Drop for TransformableFrame {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_TransformableFrameInterface_unique_delete(self.raw_unique.as_ptr()) };
    }
}

/// webrtc::TransformableVideoFrameInterface の所有ラッパー。
///
/// 映像のエンコード済みフレームに、キーフレーム判定 / RID / メタデータの
/// 取得とメタデータの設定を提供する。
pub struct TransformableVideoFrame {
    base: TransformableFrame,
}

unsafe impl Send for TransformableVideoFrame {}

impl TransformableVideoFrame {
    fn as_video_ptr(&self) -> *const ffi::webrtc_TransformableVideoFrameInterface {
        let raw = unsafe {
            ffi::webrtc_TransformableFrameInterface_cast_to_webrtc_TransformableVideoFrameInterface_const(
                self.base.as_ptr(),
            )
        };
        expect_non_null_const(
            raw,
            "webrtc_TransformableFrameInterface_cast_to_webrtc_TransformableVideoFrameInterface_const",
        )
        .as_ptr()
    }

    fn as_video_mut_ptr(&mut self) -> *mut ffi::webrtc_TransformableVideoFrameInterface {
        let raw = unsafe {
            ffi::webrtc_TransformableFrameInterface_cast_to_webrtc_TransformableVideoFrameInterface(
                self.base.as_mut_ptr(),
            )
        };
        expect_non_null(
            raw,
            "webrtc_TransformableFrameInterface_cast_to_webrtc_TransformableVideoFrameInterface",
        )
        .as_ptr()
    }

    /// 基底フレームへ戻す。
    pub fn into_base(self) -> TransformableFrame {
        self.base
    }

    /// このフレームがキーフレームかどうかを返す。
    pub fn is_key_frame(&self) -> bool {
        unsafe { ffi::webrtc_TransformableVideoFrameInterface_IsKeyFrame(self.as_video_ptr()) != 0 }
    }

    /// RID (RTP Stream ID) を返す。
    pub fn rid(&self) -> Result<Option<String>> {
        get_optional_ptr(
            "webrtc_TransformableVideoFrameInterface_Rid",
            |has, value| unsafe {
                ffi::webrtc_TransformableVideoFrameInterface_Rid(self.as_video_ptr(), has, value)
            },
        )
        .map(|raw| CxxString::from_unique(raw).to_string())
        .transpose()
    }

    /// フレームのメタデータを返す。
    pub fn metadata(&self) -> VideoFrameMetadata {
        let raw =
            unsafe { ffi::webrtc_TransformableVideoFrameInterface_Metadata(self.as_video_ptr()) };
        let raw = expect_non_null(raw, "webrtc_TransformableVideoFrameInterface_Metadata");
        VideoFrameMetadata::from_raw(raw)
    }

    /// フレームのメタデータを設定する。
    ///
    /// [VideoFrameMetadata::new] で生成して setter で書き換えたメタデータを
    /// 反映する。SVC のレイヤー切替などで利用する。
    ///
    /// 注意: 受信フレーム ([TransformableFrame::direction] が `Receiver`) では、
    /// `frame_id` と `dependencies` 以外のフィールドは変更できない。
    /// libwebrtc の `TransformableVideoReceiverFrame::SetMetadata` が
    /// 変更されたメタデータを検査し、それ以外の変更はデバッグビルドでは
    /// abort、リリースビルドでは無視される。
    /// 送信フレーム (`Sender`) では全フィールドを変更できる。
    pub fn set_metadata(&mut self, metadata: &VideoFrameMetadata) {
        unsafe {
            ffi::webrtc_TransformableVideoFrameInterface_SetMetadata(
                self.as_video_mut_ptr(),
                metadata.raw.as_ptr(),
            )
        };
    }
}

impl std::ops::Deref for TransformableVideoFrame {
    type Target = TransformableFrame;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl std::ops::DerefMut for TransformableVideoFrame {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

impl TryFrom<TransformableFrame> for TransformableVideoFrame {
    type Error = TransformableFrame;

    fn try_from(frame: TransformableFrame) -> std::result::Result<Self, Self::Error> {
        let mime = frame.mime_type().expect("BUG: failed to get the MIME type");
        if mime.starts_with("video/") {
            Ok(TransformableVideoFrame { base: frame })
        } else {
            Err(frame)
        }
    }
}

/// webrtc::TransformableAudioFrameInterface の所有ラッパー。
///
/// 音声のエンコード済みフレームに、CSRC / シーケンス番号 /
/// absolute capture timestamp / フレーム種別 / audio level の取得と
/// audio level の設定を提供する。
pub struct TransformableAudioFrame {
    base: TransformableFrame,
}

unsafe impl Send for TransformableAudioFrame {}

impl TransformableAudioFrame {
    fn as_audio_ptr(&self) -> *const ffi::webrtc_TransformableAudioFrameInterface {
        let raw = unsafe {
            ffi::webrtc_TransformableFrameInterface_cast_to_webrtc_TransformableAudioFrameInterface_const(
                self.base.as_ptr(),
            )
        };
        expect_non_null_const(
            raw,
            "webrtc_TransformableFrameInterface_cast_to_webrtc_TransformableAudioFrameInterface_const",
        )
        .as_ptr()
    }

    fn as_audio_mut_ptr(&mut self) -> *mut ffi::webrtc_TransformableAudioFrameInterface {
        let raw = unsafe {
            ffi::webrtc_TransformableFrameInterface_cast_to_webrtc_TransformableAudioFrameInterface(
                self.base.as_mut_ptr(),
            )
        };
        expect_non_null(
            raw,
            "webrtc_TransformableFrameInterface_cast_to_webrtc_TransformableAudioFrameInterface",
        )
        .as_ptr()
    }

    /// 基底フレームへ戻す。
    pub fn into_base(self) -> TransformableFrame {
        self.base
    }

    /// このフレームに含まれる CSRC (寄与ソース) の一覧を返す。
    ///
    /// 返されたスライスはフレームが保持する CSRC を借用するため、`&self` の
    /// 借用が続く間だけ利用できる。
    pub fn contributing_sources(&self) -> &[u32] {
        let mut data: *const u32 = std::ptr::null();
        let mut len = 0;
        unsafe {
            ffi::webrtc_TransformableAudioFrameInterface_GetContributingSources(
                self.as_audio_ptr(),
                &mut data,
                &mut len,
            )
        };
        if len == 0 {
            return &[];
        }
        assert!(
            !data.is_null(),
            "BUG: webrtc_TransformableAudioFrameInterface_GetContributingSources returned null"
        );
        unsafe { std::slice::from_raw_parts(data, len) }
    }

    /// このフレームのシーケンス番号を返す。
    ///
    /// 受信フレームでは受信した RTP パケットのシーケンス番号を返し、
    /// 送信フレームでは `None` を返す。
    pub fn sequence_number(&self) -> Option<u16> {
        get_optional_scalar(|has, out_value| unsafe {
            ffi::webrtc_TransformableAudioFrameInterface_SequenceNumber(
                self.as_audio_ptr(),
                has,
                out_value,
            )
        })
    }

    /// このフレームの absolute capture timestamp (ミリ秒) を返す。
    ///
    /// タイムスタンプを持たないフレームでは `None` を返す。
    pub fn absolute_capture_timestamp(&self) -> Option<u64> {
        get_optional_scalar(|has, out_value| unsafe {
            ffi::webrtc_TransformableAudioFrameInterface_AbsoluteCaptureTimestamp(
                self.as_audio_ptr(),
                has,
                out_value,
            )
        })
    }

    /// このフレームの種別を返す。
    pub fn frame_type(&self) -> TransformableAudioFrameType {
        let value =
            unsafe { ffi::webrtc_TransformableAudioFrameInterface_Type(self.as_audio_ptr()) };
        TransformableAudioFrameType::from_raw(value)
    }

    /// このフレームの audio level (dBov) を返す。
    ///
    /// audio level を持たないフレームでは `None` を返す。
    pub fn audio_level(&self) -> Option<u8> {
        get_optional_scalar(|has, out_value| unsafe {
            ffi::webrtc_TransformableAudioFrameInterface_AudioLevel(
                self.as_audio_ptr(),
                has,
                out_value,
            )
        })
    }

    /// audio level を変更できるかどうかを返す。
    pub fn can_set_audio_level(&self) -> bool {
        unsafe {
            ffi::webrtc_TransformableAudioFrameInterface_CanSetAudioLevel(self.as_audio_ptr()) != 0
        }
    }

    /// audio level (dBov) を設定する。
    ///
    /// 127 を超える値は 127 として扱われる。`None` を指定すると audio level を
    /// 未設定にする。
    pub fn set_audio_level(&mut self, audio_level_dbov: Option<u8>) {
        set_optional_scalar(audio_level_dbov, |has, value| unsafe {
            ffi::webrtc_TransformableAudioFrameInterface_SetAudioLevel(
                self.as_audio_mut_ptr(),
                has,
                value,
            )
        });
    }
}

impl std::ops::Deref for TransformableAudioFrame {
    type Target = TransformableFrame;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl std::ops::DerefMut for TransformableAudioFrame {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

impl TryFrom<TransformableFrame> for TransformableAudioFrame {
    type Error = TransformableFrame;

    fn try_from(frame: TransformableFrame) -> std::result::Result<Self, Self::Error> {
        let mime = frame.mime_type().expect("BUG: failed to get the MIME type");
        if mime.starts_with("audio/") {
            Ok(TransformableAudioFrame { base: frame })
        } else {
            Err(frame)
        }
    }
}

/// webrtc::VideoFrameMetadata のラッパー。
///
/// [TransformableVideoFrame::metadata] が返す所有型。
pub struct VideoFrameMetadata {
    raw: NonNull<ffi::webrtc_VideoFrameMetadata>,
}

unsafe impl Send for VideoFrameMetadata {}

impl VideoFrameMetadata {
    /// 新しく生成する。
    pub fn new() -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_VideoFrameMetadata_new() },
            "webrtc_VideoFrameMetadata_new",
        );
        Self { raw }
    }

    fn from_raw(raw: NonNull<ffi::webrtc_VideoFrameMetadata>) -> Self {
        Self { raw }
    }

    /// フレームタイプを返す。
    pub fn frame_type(&self) -> VideoFrameType {
        let value = unsafe { ffi::webrtc_VideoFrameMetadata_GetFrameType(self.raw.as_ptr()) };
        VideoFrameType::from_raw(value)
    }

    /// フレームタイプを設定する。
    pub fn set_frame_type(&mut self, frame_type: VideoFrameType) {
        unsafe {
            ffi::webrtc_VideoFrameMetadata_SetFrameType(self.raw.as_ptr(), frame_type.to_raw())
        };
    }

    /// 幅を返す。
    pub fn width(&self) -> u16 {
        unsafe { ffi::webrtc_VideoFrameMetadata_GetWidth(self.raw.as_ptr()) }
    }

    /// 幅を設定する。
    pub fn set_width(&mut self, width: u16) {
        unsafe { ffi::webrtc_VideoFrameMetadata_SetWidth(self.raw.as_ptr(), width) };
    }

    /// 高さを返す。
    pub fn height(&self) -> u16 {
        unsafe { ffi::webrtc_VideoFrameMetadata_GetHeight(self.raw.as_ptr()) }
    }

    /// 高さを設定する。
    pub fn set_height(&mut self, height: u16) {
        unsafe { ffi::webrtc_VideoFrameMetadata_SetHeight(self.raw.as_ptr(), height) };
    }

    /// フレーム ID を返す。
    pub fn frame_id(&self) -> Option<i64> {
        get_optional_scalar(|has, value| unsafe {
            ffi::webrtc_VideoFrameMetadata_GetFrameId(self.raw.as_ptr(), has, value)
        })
    }

    /// フレーム ID を設定する。
    pub fn set_frame_id(&mut self, frame_id: Option<i64>) {
        set_optional_scalar(frame_id, |has, value_ptr| unsafe {
            ffi::webrtc_VideoFrameMetadata_SetFrameId(self.raw.as_ptr(), has, value_ptr)
        });
    }

    /// 空間レイヤーインデックスを返す。
    pub fn spatial_index(&self) -> i32 {
        unsafe { ffi::webrtc_VideoFrameMetadata_GetSpatialIndex(self.raw.as_ptr()) }
    }

    /// 空間レイヤーインデックスを設定する。
    pub fn set_spatial_index(&mut self, spatial_index: i32) {
        unsafe { ffi::webrtc_VideoFrameMetadata_SetSpatialIndex(self.raw.as_ptr(), spatial_index) };
    }

    /// 時間レイヤーインデックスを返す。
    pub fn temporal_index(&self) -> i32 {
        unsafe { ffi::webrtc_VideoFrameMetadata_GetTemporalIndex(self.raw.as_ptr()) }
    }

    /// 時間レイヤーインデックスを設定する。
    pub fn set_temporal_index(&mut self, temporal_index: i32) {
        unsafe {
            ffi::webrtc_VideoFrameMetadata_SetTemporalIndex(self.raw.as_ptr(), temporal_index)
        };
    }

    /// フレームの依存関係 (参照フレーム ID の一覧) を返す。
    pub fn dependencies(&self) -> Option<&[i64]> {
        get_optional_slice(|has, data, len| unsafe {
            ffi::webrtc_VideoFrameMetadata_GetDependencies(self.raw.as_ptr(), has, data, len)
        })
    }

    /// フレームの依存関係 (参照フレーム ID の一覧) を設定する。
    pub fn set_dependencies(&mut self, dependencies: Option<&[i64]>) {
        set_optional_slice(dependencies, |has, data, len| unsafe {
            ffi::webrtc_VideoFrameMetadata_SetDependencies(self.raw.as_ptr(), has, data, len)
        });
    }

    /// ピクチャ内で最後のフレームかどうかを返す。
    pub fn is_last_frame_in_picture(&self) -> bool {
        unsafe { ffi::webrtc_VideoFrameMetadata_GetIsLastFrameInPicture(self.raw.as_ptr()) != 0 }
    }

    /// ピクチャ内で最後のフレームかどうかを設定する。
    pub fn set_is_last_frame_in_picture(&mut self, is_last_frame_in_picture: bool) {
        unsafe {
            ffi::webrtc_VideoFrameMetadata_SetIsLastFrameInPicture(
                self.raw.as_ptr(),
                if is_last_frame_in_picture { 1 } else { 0 },
            )
        };
    }

    /// サイマルキャストレイヤーのインデックスを返す。
    pub fn simulcast_idx(&self) -> u8 {
        unsafe { ffi::webrtc_VideoFrameMetadata_GetSimulcastIdx(self.raw.as_ptr()) }
    }

    /// サイマルキャストレイヤーのインデックスを設定する。
    pub fn set_simulcast_idx(&mut self, simulcast_idx: u8) {
        unsafe { ffi::webrtc_VideoFrameMetadata_SetSimulcastIdx(self.raw.as_ptr(), simulcast_idx) };
    }

    /// コーデックを返す。
    pub fn codec(&self) -> VideoCodecType {
        let value = unsafe { ffi::webrtc_VideoFrameMetadata_GetCodec(self.raw.as_ptr()) };
        VideoCodecType::from_raw(value)
    }

    /// コーデックを設定する。
    pub fn set_codec(&mut self, codec: VideoCodecType) {
        unsafe { ffi::webrtc_VideoFrameMetadata_SetCodec(self.raw.as_ptr(), codec.to_raw()) };
    }

    /// SSRC を返す。
    pub fn ssrc(&self) -> u32 {
        unsafe { ffi::webrtc_VideoFrameMetadata_GetSsrc(self.raw.as_ptr()) }
    }

    /// SSRC を設定する。
    pub fn set_ssrc(&mut self, ssrc: u32) {
        unsafe { ffi::webrtc_VideoFrameMetadata_SetSsrc(self.raw.as_ptr(), ssrc) };
    }

    /// 回転角度を返す。
    pub fn rotation(&self) -> VideoRotation {
        let value = unsafe { ffi::webrtc_VideoFrameMetadata_GetRotation(self.raw.as_ptr()) };
        VideoRotation::from_raw(value)
    }

    /// 回転角度を設定する。
    pub fn set_rotation(&mut self, rotation: VideoRotation) {
        unsafe { ffi::webrtc_VideoFrameMetadata_SetRotation(self.raw.as_ptr(), rotation.to_raw()) };
    }

    /// コンテンツ種別を返す。
    pub fn content_type(&self) -> VideoContentType {
        let value = unsafe { ffi::webrtc_VideoFrameMetadata_GetContentType(self.raw.as_ptr()) };
        VideoContentType::from_raw(value)
    }

    /// コンテンツ種別を設定する。
    pub fn set_content_type(&mut self, content_type: VideoContentType) {
        unsafe {
            ffi::webrtc_VideoFrameMetadata_SetContentType(self.raw.as_ptr(), content_type.to_raw())
        };
    }

    /// デコードターゲットへの依存種別の一覧を返す。
    ///
    /// 値はコピーして返す。
    pub fn decode_target_indications(&self) -> Vec<DecodeTargetIndication> {
        let mut data: *const i32 = std::ptr::null();
        let mut len = 0;
        unsafe {
            ffi::webrtc_VideoFrameMetadata_GetDecodeTargetIndications(
                self.raw.as_ptr(),
                &mut data,
                &mut len,
            )
        };
        (0..len)
            .map(|i| DecodeTargetIndication::from_raw(unsafe { *data.add(i) }))
            .collect()
    }

    /// デコードターゲットへの依存種別の一覧を設定する。
    pub fn set_decode_target_indications(&mut self, indications: &[DecodeTargetIndication]) {
        let data: Vec<i32> = indications.iter().map(|v| v.to_raw()).collect();
        unsafe {
            ffi::webrtc_VideoFrameMetadata_SetDecodeTargetIndications(
                self.raw.as_ptr(),
                data.as_ptr(),
                data.len(),
            )
        };
    }

    /// CSRC の一覧を返す。
    ///
    /// 値はコピーして返す。
    pub fn csrcs(&self) -> Vec<u32> {
        let raw = unsafe { ffi::webrtc_VideoFrameMetadata_GetCsrcs(self.raw.as_ptr()) };
        let raw = expect_non_null(raw, "webrtc_VideoFrameMetadata_GetCsrcs");
        let len = unsafe { ffi::webrtc_uint32_vector_size(raw.as_ptr()) };
        let mut result = Vec::new();
        for index in 0..len {
            let elem = unsafe { ffi::webrtc_uint32_vector_get_const(raw.as_ptr(), index) };
            let elem = expect_non_null_const(elem, "webrtc_uint32_vector_get_const");
            result.push(unsafe { ffi::webrtc_uint32_value(elem.as_ptr()) });
        }
        unsafe { ffi::webrtc_uint32_vector_delete(raw.as_ptr()) };
        result
    }

    /// CSRC の一覧を設定する。
    pub fn set_csrcs(&mut self, csrcs: &[u32]) {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_uint32_vector_new(0) },
            "webrtc_uint32_vector_new",
        );
        for value in csrcs {
            unsafe { ffi::webrtc_uint32_vector_push_back_value(raw.as_ptr(), *value) };
        }
        unsafe { ffi::webrtc_VideoFrameMetadata_SetCsrcs(self.raw.as_ptr(), raw.as_ptr()) };
        unsafe { ffi::webrtc_uint32_vector_delete(raw.as_ptr()) };
    }

    /// コーデック固有の RTP ビデオヘッダー情報を返す。
    pub fn rtp_video_header_codec_specifics(&self) -> RTPVideoHeaderCodecSpecifics {
        let raw_unique = expect_non_null(
            unsafe {
                ffi::webrtc_VideoFrameMetadata_GetRTPVideoHeaderCodecSpecifics(self.raw.as_ptr())
            },
            "webrtc_VideoFrameMetadata_GetRTPVideoHeaderCodecSpecifics",
        );
        let raw =
            unsafe { ffi::webrtc_RTPVideoHeaderCodecSpecifics_unique_get(raw_unique.as_ptr()) };
        let index = unsafe { ffi::webrtc_RTPVideoHeaderCodecSpecifics_index(raw) };
        let value = match index {
            0 => RTPVideoHeaderCodecSpecifics::None,
            1 => {
                let vp8 =
                    unsafe { ffi::webrtc_RTPVideoHeaderCodecSpecifics_get_RTPVideoHeaderVP8(raw) };
                let vp8 = NonNull::new(vp8).expect(
                    "BUG: the accessor returned null although the index is RTPVideoHeaderVP8",
                );
                RTPVideoHeaderCodecSpecifics::VP8(unsafe {
                    RTPVideoHeaderVP8::copy_from_raw(vp8.as_ptr())
                })
            }
            2 => {
                let vp9 =
                    unsafe { ffi::webrtc_RTPVideoHeaderCodecSpecifics_get_RTPVideoHeaderVP9(raw) };
                let vp9 = NonNull::new(vp9).expect(
                    "BUG: the accessor returned null although the index is RTPVideoHeaderVP9",
                );
                RTPVideoHeaderCodecSpecifics::VP9(unsafe {
                    RTPVideoHeaderVP9::copy_from_raw(vp9.as_ptr())
                })
            }
            3 => {
                let h264 =
                    unsafe { ffi::webrtc_RTPVideoHeaderCodecSpecifics_get_RTPVideoHeaderH264(raw) };
                let h264 = NonNull::new(h264).expect(
                    "BUG: the accessor returned null although the index is RTPVideoHeaderH264",
                );
                RTPVideoHeaderCodecSpecifics::H264(unsafe {
                    RTPVideoHeaderH264::copy_from_raw(h264.as_ptr())
                })
            }
            _ => unreachable!("BUG: unknown RTPVideoHeaderCodecSpecifics index: {}", index),
        };
        unsafe { ffi::webrtc_RTPVideoHeaderCodecSpecifics_unique_delete(raw_unique.as_ptr()) };
        value
    }

    /// コーデック固有の RTP ビデオヘッダー情報を設定する。
    pub fn set_rtp_video_header_codec_specifics(&mut self, value: RTPVideoHeaderCodecSpecifics) {
        let raw_unique = match value {
            RTPVideoHeaderCodecSpecifics::None => unsafe {
                ffi::webrtc_RTPVideoHeaderCodecSpecifics_new_monostate()
            },
            RTPVideoHeaderCodecSpecifics::VP8(header) => unsafe {
                ffi::webrtc_RTPVideoHeaderCodecSpecifics_new_RTPVideoHeaderVP8(header.as_ptr())
            },
            RTPVideoHeaderCodecSpecifics::VP9(header) => unsafe {
                ffi::webrtc_RTPVideoHeaderCodecSpecifics_new_RTPVideoHeaderVP9(header.as_ptr())
            },
            RTPVideoHeaderCodecSpecifics::H264(header) => unsafe {
                ffi::webrtc_RTPVideoHeaderCodecSpecifics_new_RTPVideoHeaderH264(header.as_ptr())
            },
        };
        let raw_unique = expect_non_null(raw_unique, "webrtc_RTPVideoHeaderCodecSpecifics_new_*");
        let raw =
            unsafe { ffi::webrtc_RTPVideoHeaderCodecSpecifics_unique_get(raw_unique.as_ptr()) };
        unsafe {
            ffi::webrtc_VideoFrameMetadata_SetRTPVideoHeaderCodecSpecifics(self.raw.as_ptr(), raw)
        };
        unsafe { ffi::webrtc_RTPVideoHeaderCodecSpecifics_unique_delete(raw_unique.as_ptr()) };
    }
}

impl Default for VideoFrameMetadata {
    fn default() -> Self {
        Self::new()
    }
}

impl Clone for VideoFrameMetadata {
    fn clone(&self) -> Self {
        let raw = expect_non_null(
            unsafe { ffi::webrtc_VideoFrameMetadata_copy(self.raw.as_ptr()) },
            "webrtc_VideoFrameMetadata_copy",
        );
        Self { raw }
    }
}

impl std::fmt::Debug for VideoFrameMetadata {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VideoFrameMetadata")
            .field("frame_type", &self.frame_type())
            .field("width", &self.width())
            .field("height", &self.height())
            .field("frame_id", &self.frame_id())
            .field("spatial_index", &self.spatial_index())
            .field("temporal_index", &self.temporal_index())
            .field("dependencies", &self.dependencies())
            .field("is_last_frame_in_picture", &self.is_last_frame_in_picture())
            .field("simulcast_idx", &self.simulcast_idx())
            .field("codec", &self.codec())
            .field("ssrc", &self.ssrc())
            .field("rotation", &self.rotation())
            .field("content_type", &self.content_type())
            .field(
                "decode_target_indications",
                &self.decode_target_indications(),
            )
            .field("csrcs", &self.csrcs())
            .field(
                "rtp_video_header_codec_specifics",
                &self.rtp_video_header_codec_specifics(),
            )
            .finish()
    }
}

impl Drop for VideoFrameMetadata {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_VideoFrameMetadata_delete(self.raw.as_ptr()) };
    }
}
