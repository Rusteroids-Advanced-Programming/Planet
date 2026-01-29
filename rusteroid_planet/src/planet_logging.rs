//! # The 'Planet Logging' module
//!
//! This module contains the implementation to the planets logging functions used elsewhere in
//! project to send logs about events happening in the planet.

use crate::ai::planet_ai::RusteroidAI;
use common_game::components::resource::BasicResourceType;
use common_game::components::rocket::Rocket;
use common_game::logging::{ActorType, Channel, EventType, LogEvent, Participant, Payload};
use common_game::utils::ID;

/// Creates 'Orchestrator' Participant for logging. Orchestrators set ID is '0'.
///
/// # Returns
/// - 'Participant(Orchestrator, id)'
pub fn create_orchestrator_participant() -> Participant {
    Participant::new(ActorType::Orchestrator, 0 as ID)
}

/// Creates planet Participant for logging.
///
/// # Parameters
/// - 'id': ID of the planet
///
/// # Returns
/// - 'Participant(Planet, id)'
pub fn create_planet_participant(id: ID) -> Participant {
    Participant::new(ActorType::Planet, id)
}

/// Creates explorer Participant for logging.
///
/// - 'id': ID of the explorer
///
/// # Returns
/// - 'Participant(Explorer, id)'
pub fn create_explorer_participant(id: ID) -> Participant {
    Participant::new(ActorType::Explorer, id)
}

/// Sets payloads for the logs.
///
/// # Parameters
/// - 'key_values': contains the key values for payload
///
/// # Returns
/// - 'BTreeMap<String, String>' standard structure of 'Payload'
pub fn set_payload(key_values: Vec<(String, String)>) -> Payload {
    let mut result = Payload::new();
    for (key, value) in key_values {
        result.insert(key, value);
    }
    result
}

/// Sends planet AI stopped log to logs.
///
/// # Parameters
/// - 'ai': planet AI
/// - 'receiver': the receiver of the log (None, Some(Participant))
/// - 'just_set': tells if the planet AI was just stopped (true, false)
pub fn emit_stopped_log(ai: &RusteroidAI, receiver: Option<Participant>, just_set: bool) {
    // Sets the key message
    let mut key = "Planet AI is Stopped".to_string();
    if just_set {
        key = "Planet AI has just been Stopped".to_string();
    }
    // Sets the payload using key and ai
    let payload = set_payload(vec![(key, format!("Planet {}", ai.id))]);
    let sender = Some(ai.planet_participant.clone());
    // Creates the log
    let log = LogEvent::new(
        sender,
        receiver,
        EventType::MessagePlanetToOrchestrator,
        Channel::Info,
        payload,
    );
    // Sends log
    log.emit();
}

/// Sends planet stopped log to orchestrator.
///
/// # Parameters
/// - 'ai': the planet AI
pub fn send_stopped_log_to_orchestrator(ai: &RusteroidAI) {
    emit_stopped_log(ai, Some(ai.orchestrator_participant.clone()), false);
}

/// Sends planet stopped log to explorer.
///
/// # Parameters
/// - 'ai': the planet AI
/// - 'explorer_id': ID of the explorer who the log is sent to
pub fn send_stopped_log_to_explorer(ai: &RusteroidAI, explorer_id: ID) {
    let explorer_participant = create_explorer_participant(explorer_id);
    emit_stopped_log(ai, Some(explorer_participant), false);
}

/// Sends message received log to logs channel.
///
/// # Parameters
/// - 'ai': the planet AI
/// - 'object_received': type of object received (Sunray, Asteroid, etc.)
/// - 'sender': sender of the log
/// - 'count': possible total count of received objects
/// - 'from_explorer': Option if sender was an explorer (Some(ID), None)
pub fn send_something_received_log(
    ai: &RusteroidAI,
    object_received: String,
    sender: Option<Participant>,
    count: Option<usize>,
    from_explorer: Option<ID>,
) {
    // Payload key and value formation
    let key = format!("{} Received", object_received);
    let mut value = format!("Planet {} received {}", ai.id, object_received);

    let mut event_type = EventType::MessageOrchestratorToPlanet;

    // Change value if there is Some(amount) of objects received
    match count {
        Some(count) => {
            value = format!("{} {}", value, count);
        }
        _ => {}
    }

    // Change value and event_type if sent by explorer
    match from_explorer {
        Some(from_explorer) => {
            value = format!("{} from Explorer {}", value, from_explorer);
            event_type = EventType::MessageExplorerToPlanet;
        }
        _ => {}
    }

    // Creates Payload
    let payload = set_payload(vec![(key, value)]);
    // Creates log
    let log = LogEvent::new(
        sender,
        Some(ai.planet_participant.clone()),
        event_type,
        Channel::Trace,
        payload,
    );
    // Sends log
    log.emit();
}

/// Sends response log to a received message.
///
/// # Parameters
/// - 'ai': the planet AI
/// - 'response_name': name of the response log
/// - 'receiver': receiver of the response log (Some(Participant))
/// - 'to_explorer': Option if receiver is an explorer (Some(ID), None)
pub fn sending_response_log(
    ai: &RusteroidAI,
    response_name: String,
    receiver: Option<Participant>,
    to_explorer: Option<ID>,
) {
    // Payload key and value formation
    let key = format!("Sending {}", response_name);
    let mut value = format!("Planet {} is sending {}", ai.id, response_name);

    let mut event_type = EventType::MessagePlanetToOrchestrator;

    // Changes value and event_type if response received by explorer
    match to_explorer {
        Some(to_explorer) => {
            value = format!("{} to Explorer {}", value, to_explorer);
            event_type = EventType::MessagePlanetToExplorer;
        }
        None => {}
    }

    // Creates Payload
    let payload = set_payload(vec![(key, value)]);
    // Creates log
    let log = LogEvent::new(
        Some(ai.planet_participant.clone()),
        receiver,
        event_type,
        Channel::Trace,
        payload,
    );
    // Sends log
    log.emit();
}

/// Sends a log when a rocket has been built.
///
/// # Parameters
/// - 'ai': the planet AI
pub fn rocket_built_log(ai: &RusteroidAI) {
    // Creates Payload
    let payload = set_payload(vec![(
        "Rocket Built".to_string(),
        format!("Planet {} built a rocket", ai.id),
    )]);
    // Creates log
    let log = LogEvent::new(
        Some(ai.planet_participant.clone()),
        None,
        EventType::InternalPlanetAction,
        Channel::Info,
        payload,
    );
    // Sends log
    log.emit();
}

/// Sends a log when the planet has charged an EnergyCell with a Sunray.
///
/// # Parameters
/// - 'ai': the planet AI
/// - 'stored': true if successfully stored a Sunray, false elseway
/// - 'charged_cells': amount of charged cells on the planet
pub fn sunray_storage_log(ai: &RusteroidAI, stored: bool, charged_cells: usize) {
    let key: String;
    let mut value: String;
    // Checks if successfully stored, set Payload key and value accordingly
    if stored {
        key = "Sunray Stored".to_string();
        value = format!("Planet {} stored a sunray.", ai.id);
    } else {
        key = "Sunray Discarded".to_string();
        value = format!("Planet {} discarded a sunray.", ai.id);
    }
    // Adds previous value to complete value
    value = format!("{} There are {} charged energy cells", value, charged_cells);

    // Creates Payload
    let payload = set_payload(vec![(key, value)]);
    // Creates log
    let log = LogEvent::new(
        Some(ai.planet_participant.clone()),
        None,
        EventType::InternalPlanetAction,
        Channel::Trace,
        payload,
    );
    // Sends log
    log.emit();
}

/// Sends asteroid defence log depending on the result. Whether the planet successfully defended
/// itself or if it got destroyed by the asteroid.
///
/// # Parameters
/// - 'ai': the planet AI
/// - 'defended': contains the possibly used rocket inside an option
/// - 'asteroid_num': total count of asteroids sent in the game
pub fn asteroid_defense_log(ai: &RusteroidAI, defended: &Option<Rocket>, asteroid_num: usize) {
    // Sets Payload key
    let key = "Asteroid Defense".to_string();
    let value: String;

    // Depending on the result, sets Payload value
    match defended {
        Some(_) => {
            value = format!(
                "Planet {} defended from asteroid #{} with a rocket",
                ai.id, asteroid_num
            );
        }
        None => {
            value = format!(
                "Planet {} could not defend from asteroid #{}",
                ai.id, asteroid_num
            );
        }
    }

    // Creates Payload
    let payload = set_payload(vec![(key, value)]);
    // Creates log
    let log = LogEvent::new(
        Some(ai.planet_participant.clone()),
        None,
        EventType::InternalPlanetAction,
        Channel::Info,
        payload,
    );
    // Sends log
    log.emit();
}

/// Sends resource generated log to game logs.
///
/// # Parameters
/// - 'ai': the planet AI
/// - 'basic_resource_type': type of resource generated
/// - 'for_explorer': ID of the explorer who the resource is generated to
pub fn resource_generated_log(
    ai: &RusteroidAI,
    basic_resource_type: BasicResourceType,
    for_explorer: ID,
) {
    // Sets Payload key and value
    let key = "Resource Generated".to_string();
    let value = format!(
        "Planet {} generated a {:?} for Explorer #{}",
        ai.id, basic_resource_type, for_explorer
    );
    // Creates Payload
    let payload = set_payload(vec![(key, value)]);
    // Creates log
    let log = LogEvent::new(
        Some(ai.planet_participant.clone()),
        None,
        EventType::InternalPlanetAction,
        Channel::Info,
        payload,
    );
    // Sends log
    log.emit();
}
