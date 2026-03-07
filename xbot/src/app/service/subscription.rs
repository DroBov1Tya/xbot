use base64::{Engine, engine::general_purpose};
use image::Luma;
use qrcode::QrCode;
use std::{
    collections::HashMap,
    error::Error,
    io::Cursor,
    time::{SystemTime, UNIX_EPOCH},
};
use tracing::{error, info, warn};

use crate::constants;
