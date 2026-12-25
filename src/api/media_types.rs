use crate::ffi;

/// webrtc::MediaType のラッパー。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MediaType {
    Audio,
    Video,
    Data,
    Unsupported,
    Any,
    Unknown(i32),
}

impl MediaType {
    pub fn from_raw(v: i32) -> Self {
        unsafe {
            if v == ffi::webrtc_MediaType_AUDIO {
                MediaType::Audio
            } else if v == ffi::webrtc_MediaType_VIDEO {
                MediaType::Video
            } else if v == ffi::webrtc_MediaType_DATA {
                MediaType::Data
            } else if v == ffi::webrtc_MediaType_UNSUPPORTED {
                MediaType::Unsupported
            } else if v == ffi::webrtc_MediaType_ANY {
                MediaType::Any
            } else {
                MediaType::Unknown(v)
            }
        }
    }

    pub fn to_raw(&self) -> i32 {
        match self {
            MediaType::Audio => unsafe { ffi::webrtc_MediaType_AUDIO },
            MediaType::Video => unsafe { ffi::webrtc_MediaType_VIDEO },
            MediaType::Data => unsafe { ffi::webrtc_MediaType_DATA },
            MediaType::Unsupported => unsafe { ffi::webrtc_MediaType_UNSUPPORTED },
            MediaType::Any => unsafe { ffi::webrtc_MediaType_ANY },
            MediaType::Unknown(v) => *v,
        }
    }
}
