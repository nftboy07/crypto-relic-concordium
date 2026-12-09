//! AgentActionLog — an on-chain audit trail for AI-agent tool calls.
//!
//! Part of the "Crypto Relic" guardrailed agent toolkit (Concordium Trusted
//! Agents Hackathon, Encode Club). Every guarded tool call an agent performs
//! through the gateway is recorded here, bound to the agent's Concordium
//! account (the accountable owner). The log is designed to support
//! EU AI Act Article 12 record-keeping: what the agent did, which tool it
//! used, a hash of the action payload, and when — attributable to a verified
//! Concordium identity holder, without putting any personal data on-chain.

use concordium_std::*;

/// One recorded agent action.
#[derive(Serial, Deserial, SchemaType, Clone)]
pub struct ActionEntry {
    /// The agent account that performed the action (the accountable owner).
    pub agent: AccountAddress,
    /// Name of the tool that was invoked, e.g. "web.fetch" or "wallet.transfer".
    pub tool: String,
    /// SHA-256 hash of the canonical action payload (arguments + result).
    pub action_hash: [u8; 32],
    /// Block timestamp (milliseconds since epoch) when the action was logged.
    pub timestamp: u64,
    /// Sequential index of this entry.
    pub seq: u64,
}

/// Contract state.
#[derive(Serial, Deserial, StateClone)]
#[concordium(state_parameter = "S")]
pub struct State<S> {
    /// The accountable owner account; only this account may log actions.
    pub owner: AccountAddress,
    /// Optional Agent Registry (CIS-8004) id this log belongs to.
    pub registry_agent_id: Option<u64>,
    /// All recorded actions, keyed by sequence number.
    pub entries: StateMap<u64, ActionEntry, S>,
    /// Next sequence number.
    pub next_seq: u64,
}

/// Init parameters.
#[derive(Serial, Deserial, SchemaType)]
pub struct InitParams {
    /// Optional Agent Registry (CIS-8004) agent id to bind this log to.
    pub registry_agent_id: Option<u64>,
}

/// Parameters for `logAction`.
#[derive(Serial, Deserial, SchemaType)]
pub struct LogActionParams {
    pub tool: String,
    pub action_hash: [u8; 32],
}

/// Event emitted when an action is logged.
#[derive(Serial, Deserial, SchemaType)]
pub enum Event {
    ActionLogged {
        seq: u64,
        agent: AccountAddress,
        tool: String,
        action_hash: [u8; 32],
    },
}

#[init(contract = "agent_action_log", parameter = "InitParams", event = "Event")]
fn init<S: HasStateApi>(
    ctx: &InitContext,
    state_builder: &mut StateBuilder<S>,
    params: InitParams,
) -> InitResult<State<S>> {
    let owner = match ctx.init_origin() {
        Address::Account(a) => a,
        Address::Contract(_) => bail!(Error::NotAccount),
    };
    let state = State {
        owner,
        registry_agent_id: params.registry_agent_id,
        entries: state_builder.new_map(),
        next_seq: 0,
    };
    Ok(state)
}

#[derive(Serial, Deserial, SchemaType, PartialEq, Eq, Debug)]
pub enum Error {
    NotOwner,
    NotAccount,
    LogFull,
}

impl From<Error> for Reject {
    fn from(e: Error) -> Self {
        Self::new(e).unwrap_abort()
    }
}

/// Record one guarded tool call. Only the owner (the agent's accountable
/// account) may log. Returns the sequence number of the new entry.
#[receive(
    contract = "agent_action_log",
    name = "logAction",
    parameter = "LogActionParams",
    return_value = "u64",
    event = "Event",
    mutable
)]
fn log_action<S: HasStateApi>(
    ctx: &ReceiveContext,
    host: &mut impl HasHost<State<S>, StateApiType = S>,
    params: LogActionParams,
) -> ReceiveResult<u64> {
    let sender = match ctx.sender() {
        Address::Account(a) => a,
        Address::Contract(_) => bail!(Error::NotAccount),
    };
    let (state, builder) = host.state_and_builder();
    ensure!(sender == state.owner, Error::NotOwner);

    let seq = state.next_seq;
    let entry = ActionEntry {
        agent: sender,
        tool: params.tool.clone(),
        action_hash: params.action_hash,
        timestamp: ctx.metadata().slot_time().millis,
        seq,
    };
    state
        .entries
        .insert(seq, entry)
        .map_err(|_| Error::LogFull)?;
    state.next_seq = seq + 1;

    builder.emit_event(Event::ActionLogged {
        seq,
        agent: sender,
        tool: params.tool,
        action_hash: params.action_hash,
    });
    Ok(seq)
}

/// View: number of recorded actions.
#[receive(contract = "agent_action_log", name = "count", return_value = "u64")]
fn count<S: HasStateApi>(
    _ctx: &ReceiveContext,
    host: &impl HasHost<State<S>, StateApiType = S>,
) -> ReceiveResult<u64> {
    Ok(host.state().next_seq)
}

/// View parameters for `getEntry`.
#[derive(Serial, Deserial, SchemaType)]
pub struct GetEntryParams {
    pub seq: u64,
}

/// View: fetch one recorded action by sequence number.
#[receive(
    contract = "agent_action_log",
    name = "getEntry",
    parameter = "GetEntryParams",
    return_value = "Option<ActionEntry>"
)]
fn get_entry<S: HasStateApi>(
    _ctx: &ReceiveContext,
    host: &impl HasHost<State<S>, StateApiType = S>,
    params: GetEntryParams,
) -> ReceiveResult<Option<ActionEntry>> {
    let state = host.state();
    Ok(state.entries.get(&params.seq).map(|e| (*e).clone()))
}

/// View: the accountable owner and bound registry agent id.
#[derive(Serial, Deserial, SchemaType)]
pub struct Info {
    pub owner: AccountAddress,
    pub registry_agent_id: Option<u64>,
}

#[receive(contract = "agent_action_log", name = "info", return_value = "Info")]
fn info<S: HasStateApi>(
    _ctx: &ReceiveContext,
    host: &impl HasHost<State<S>, StateApiType = S>,
) -> ReceiveResult<Info> {
    let state = host.state();
    Ok(Info {
        owner: state.owner,
        registry_agent_id: state.registry_agent_id,
    })
}
