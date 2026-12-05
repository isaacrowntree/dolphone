//! Which of phoned's calls a front end means, decided once for all of them: a
//! button that says Answer, End or Swap must act on the same call on the panel and
//! on the desktop.

use phone_api::CallInfo;
use phone_core::model::CallState;

fn state(c: &CallInfo) -> CallState {
    CallState::from_u8(c.state)
}

/// The call asking to be answered: ringing in, or waiting behind another.
pub fn ringing(calls: &[CallInfo]) -> Option<&CallInfo> {
    calls.iter().find(|c| state(c).ringing_in())
}

/// The call End ends and the call screen is about: the active one, else any live
/// one that is not ringing in. Never a ringing call: ending is not declining.
pub fn current(calls: &[CallInfo]) -> Option<&CallInfo> {
    calls
        .iter()
        .find(|c| state(c) == CallState::Active)
        .or_else(|| calls.iter().find(|c| state(c).live() && !state(c).ringing_in()))
}

/// The other call, when there are two: held, or being dialled while one is active.
pub fn other(calls: &[CallInfo]) -> Option<&CallInfo> {
    let cur = current(calls)?.id;
    calls.iter().find(|c| c.id != cur && state(c).live() && !state(c).ringing_in())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(id: u32, s: CallState) -> CallInfo {
        CallInfo {
            id,
            number: String::new(),
            direction: 0,
            state: s as u8,
            connected_at: 0,
            muted: false,
            emergency: false,
            internet: false,
        }
    }

    #[test]
    fn ending_a_call_being_dialled_never_ends_the_one_ringing_in() {
        let calls = [call(1, CallState::Waiting), call(2, CallState::Dialing)];
        assert_eq!(current(&calls).map(|c| c.id), Some(2));
        assert_eq!(ringing(&calls).map(|c| c.id), Some(1));
        assert!(other(&calls).is_none());
    }

    #[test]
    fn a_ringing_call_alone_is_no_current_call() {
        assert!(current(&[call(1, CallState::RingingIn)]).is_none());
    }

    #[test]
    fn the_active_call_comes_first_and_the_held_one_is_the_other() {
        let calls = [call(1, CallState::Held), call(2, CallState::Active)];
        assert_eq!(current(&calls).map(|c| c.id), Some(2));
        assert_eq!(other(&calls).map(|c| c.id), Some(1));
    }
}
