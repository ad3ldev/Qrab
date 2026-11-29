use std::{collections::HashMap, sync::LazyLock};

use crate::libs::{corrections::ErrorCorrectionLevels, modes::QRModes};

pub type QRCodeVersionType = u8;
pub type DataCapacityMap =
    LazyLock<HashMap<QRCodeVersionType, HashMap<ErrorCorrectionLevels, HashMap<QRModes, u16>>>>;
