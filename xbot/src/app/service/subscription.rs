use base64::{engine::general_purpose, Engine};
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