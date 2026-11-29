use std::{collections::HashMap, sync::LazyLock};

use crate::libs::{corrections::ErrorCorrectionLevels, modes::QRModes};

pub type QRCodeVersion = u8;
pub type DataCapacityMap =
    LazyLock<HashMap<ErrorCorrectionLevels, HashMap<QRModes, HashMap<QRCodeVersion, u16>>>>;
