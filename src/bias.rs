use core::mem::MaybeUninit;
use fusion_imu_sys as sys;
use crate::Vector3;

/// Gyroscope offset algorithm structure.
pub struct FusionOffset {
    inner: sys::FusionBias,
}


impl FusionOffset {
    /// Create a new `FusionOffset` instance.
    /// Arguments:
    /// `sample_rate` samplerate in Hz.
    /// 
    pub fn new(sample_rate: f32, stationary_threshold: Option<f32>, stationary_period: Option<f32>) -> Self {
        let mut bias = MaybeUninit::uninit();
        let mut setting = unsafe {sys::fusionBiasDefaultSettings};
        setting.sampleRate = sample_rate;
        if let Some(threshold) = stationary_threshold {
            setting.stationaryThreshold = threshold;
        }

        if let Some(period) = stationary_period {
            setting.stationaryPeriod = period;
        }

        unsafe {
            sys::FusionBiasInitialise(bias.as_mut_ptr());
            sys::FusionBiasSetSettings(bias.as_mut_ptr(),&setting as _);
            FusionOffset {
                inner: bias.assume_init(),
            }
        }
    }

    /// Updates the gyroscope offset algorithm and returns the corrected
    /// gyroscope measurement. Values are in degrees per second.
    pub fn update(&mut self, gyroscope: Vector3) -> Vector3 {
        unsafe {
            sys::FusionBiasUpdate(&mut self.inner as *mut sys::FusionBias, gyroscope.into())
                .into()
        }
    }
}
