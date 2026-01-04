use crate::state::structures::{DeviceConfig, MouseEvent, InputType};
use std::time::Instant;

/// OneEuroFilter implementation for signal smoothing
/// See: http://cristal.univ-lille.fr/~casiez/1euro/
pub struct OneEuroFilter {
    min_cutoff: f32, // Minimum cutoff frequency
    beta: f32,       // Speed coefficient
    d_cutoff: f32,   // Cutoff for derivative
    x_prev: Option<f32>,
    dx_prev: Option<f32>,
    t_prev: Option<Instant>,
}

impl Clone for OneEuroFilter {
    fn clone(&self) -> Self {
        // Instant cannot be cloned, so we reset the time-related state
        // This effectively resets the filter but preserves the configuration
        Self {
            min_cutoff: self.min_cutoff,
            beta: self.beta,
            d_cutoff: self.d_cutoff,
            x_prev: self.x_prev,
            dx_prev: self.dx_prev,
            t_prev: None, // Reset timestamp to avoid cloning Instant
        }
    }
}

impl OneEuroFilter {
    pub fn new(min_cutoff: f32, beta: f32) -> Self {
        Self {
            min_cutoff,
            beta,
            d_cutoff: 1.0,
            x_prev: None,
            dx_prev: None,
            t_prev: None,
        }
    }

    pub fn filter(&mut self, x: f32, t: Instant) -> f32 {
        if self.t_prev.is_none() {
            self.x_prev = Some(x);
            self.dx_prev = Some(0.0);
            self.t_prev = Some(t);
            return x;
        }

        let t_prev = self.t_prev.unwrap();
        // Calculate dt in seconds
        let dt = t.duration_since(t_prev).as_secs_f32();
        
        // If dt is too small, return previous value to avoid instability
        if dt < 0.00001 {
            return self.x_prev.unwrap();
        }

        // Compute the filtered signal
        let alpha_d = self.alpha(dt, self.d_cutoff);
        let dx = (x - self.x_prev.unwrap()) / dt;
        let dx_hat = self.exponential_smoothing(alpha_d, dx, self.dx_prev.unwrap());

        // Update cutoff frequency based on speed
        let cutoff = self.min_cutoff + self.beta * dx_hat.abs();
        let alpha = self.alpha(dt, cutoff);
        let x_hat = self.exponential_smoothing(alpha, x, self.x_prev.unwrap());

        self.x_prev = Some(x_hat);
        self.dx_prev = Some(dx_hat);
        self.t_prev = Some(t);

        x_hat
    }

    fn alpha(&self, dt: f32, cutoff: f32) -> f32 {
        let tau = 1.0 / (2.0 * std::f32::consts::PI * cutoff);
        1.0 / (1.0 + tau / dt)
    }

    fn exponential_smoothing(&self, alpha: f32, x: f32, x_prev: f32) -> f32 {
        alpha * x + (1.0 - alpha) * x_prev
    }
    
    pub fn reset(&mut self) {
        self.x_prev = None;
        self.dx_prev = None;
        self.t_prev = None;
    }
}

pub struct InputManager {
    config: DeviceConfig,
    filter_x: OneEuroFilter,
    filter_y: OneEuroFilter,
    filter_pressure: OneEuroFilter,
    last_raw_event: Option<MouseEvent>,
}

impl Clone for InputManager {
    fn clone(&self) -> Self {
        Self {
            config: self.config.clone(),
            filter_x: self.filter_x.clone(),
            filter_y: self.filter_y.clone(),
            filter_pressure: self.filter_pressure.clone(),
            last_raw_event: self.last_raw_event.clone(),
        }
    }
}

impl InputManager {
    pub fn new(config: DeviceConfig) -> Self {
        Self {
            config,
            // Parameters tuned for typical mouse/touch input
            // min_cutoff: 1.0 Hz (filters jitter when slow)
            // beta: 0.007 (adapts to high speed quickly)
            filter_x: OneEuroFilter::new(1.0, 0.007),
            filter_y: OneEuroFilter::new(1.0, 0.007),
            filter_pressure: OneEuroFilter::new(1.0, 0.1),
            last_raw_event: None,
        }
    }

    pub fn update_config(&mut self, config: DeviceConfig) {
        self.config = config;
    }
    
    pub fn reset_filters(&mut self) {
        self.filter_x.reset();
        self.filter_y.reset();
        self.filter_pressure.reset();
        self.last_raw_event = None;
    }

    pub fn process(&mut self, event: MouseEvent) -> MouseEvent {
        // Check for discontinuity (e.g. large time gap or distance), if so reset filters
        if let Some(last) = &self.last_raw_event {
            let dt = event.timestamp.duration_since(last.timestamp).as_secs_f32();
            if dt > 0.5 { // If more than 500ms gap, reset filters
                self.reset_filters();
            }
        }

        // 1. Calibration
        // Apply manual calibration offset
        let mut x = event.screen_x + self.config.calibration_offset.0;
        let mut y = event.screen_y + self.config.calibration_offset.1;
        let mut pressure = event.pressure;

        // 2. Smooth coordinates
        x = self.filter_x.filter(x, event.timestamp);
        y = self.filter_y.filter(y, event.timestamp);
        
        // Smooth pressure for pen/touch
        if event.input_type != InputType::Mouse {
             pressure = self.filter_pressure.filter(pressure, event.timestamp);
        } else {
            // For mouse, we might want to simulate pressure based on velocity if needed,
            // but for now keep it constant or as is.
        }

        // 3. Compensation
        // Tilt compensation: offset based on pen angle.
        // Formula: offset = tan(tilt) * height_factor
        if event.input_type == InputType::Pen {
            // Assume 2.0 pixel offset per tan(tilt) unit as a dummy "height"
            let height_factor = 2.0; 
            x += event.tilt.0.tan() * height_factor;
            y += event.tilt.1.tan() * height_factor;
        }

        // 4. Boundary & Sanity
        // Ensure pressure is valid
        pressure = pressure.clamp(0.0, 1.0);
        
        // Prevent NaN
        if x.is_nan() { x = event.screen_x; }
        if y.is_nan() { y = event.screen_y; }

        self.last_raw_event = Some(event.clone());

        MouseEvent {
            screen_x: x,
            screen_y: y,
            pressure,
            ..event
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn test_one_euro_filter() {
        let mut filter = OneEuroFilter::new(1.0, 0.0);
        let t0 = Instant::now();
        
        let x1 = filter.filter(10.0, t0);
        assert_eq!(x1, 10.0);
        
        let x2 = filter.filter(10.0, t0 + Duration::from_millis(16));
        assert_eq!(x2, 10.0); // No change, should remain same
        
        // Step response
        let x3 = filter.filter(20.0, t0 + Duration::from_millis(32));
        assert!(x3 > 10.0 && x3 < 20.0); // Should be smoothed
    }

    #[test]
    fn test_input_manager_process() {
        let config = DeviceConfig::default();
        let mut manager = InputManager::new(config);
        
        let t0 = Instant::now();
        let event = MouseEvent {
            screen_x: 100.0,
            screen_y: 100.0,
            pressure: 0.5,
            tilt: (0.0, 0.0),
            input_type: InputType::Mouse,
            timestamp: t0,
        };
        
        let processed = manager.process(event.clone());
        assert_eq!(processed.screen_x, 100.0);
        
        // Test calibration
        let mut config = DeviceConfig::default();
        config.calibration_offset = (10.0, 5.0);
        manager.update_config(config);
        
        let event2 = MouseEvent {
            screen_x: 100.0,
            screen_y: 100.0,
            pressure: 0.5,
            tilt: (0.0, 0.0),
            input_type: InputType::Mouse,
            timestamp: t0 + Duration::from_millis(16),
        };
        
        let processed2 = manager.process(event2);
        // Should be around 110.0, 105.0 but smoothed.
        // Since previous was 100, target is 110. Smoothing will make it < 110.
        assert!(processed2.screen_x > 100.0);
        assert!(processed2.screen_y > 100.0);
    }
}
