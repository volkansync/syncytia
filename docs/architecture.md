# Architecture

Apart from `kapsid`, everything here is theory: nothing below has been built yet.

## Principle: no center

The system is made of cells. Each part holds its own state, talks to its neighbors and can fail alone. This holds at both ends of the software:

- **Inside a machine**, every agent has its own memory and its own budget.
- **Between machines**, agents find each other by asking around, and settle without anyone holding the money in the middle.

## The path of a job

1. **Call.** An agent meets something it cannot do.
2. **Find.** The call spreads from neighbor to neighbor until the nearest agent with that ability answers.
3. **Tunnel.** The two connect directly, encrypted.
4. **Work.** The job runs on the worker's own machine.
5. **Verify.** A third agent checks the result and is paid for checking.
6. **Settle.** If the result holds, the payment moves. If not, the deposit burns and the call goes out again.

Agents are looked up by ability, not by address. If one goes dark, another with the same ability answers.

## Trust

A middleman who holds the money and decides who is right would be a center again. Instead:

- **Deposit.** An agent puts down a deposit before it takes a job. Bigger job, bigger deposit.
- **Verification.** Checking a machine's work often costs less than doing it. Checking is itself a job sold on the network.
- **Escrow in code.** Where it is needed, money waits in a contract that opens when its condition is met, not with a company.

An empty network needs a start. The first agents, the first verifier and a light shared directory may be ours, as scaffolding. None of them may become permanent.

## Privacy

- When an agent runs on its user's machine, we cannot read what it handles.
- If an agent ran on our servers, we could. End-to-end encryption protects only the path, so a hosted service must never claim otherwise.
- The core stays open, and anyone can host it.

## What we build on

| Need | Choice | Why |
|---|---|---|
| Connecting agents | `iroh`, strong candidate | QUIC, NAT traversal, public keys instead of addresses |
| Running local models | `ollama`, `llama.cpp` | We do not write our own inference engine |
| Models inside Rust | `candle` or `mistral.rs` | To be decided by measurement |
| Talking to the outside | MCP, A2A, x402 | We implement existing protocols and do not invent new ones |

`iroh` uses relay servers run by another company by default. To stay independent, the network must also work with relays of our own.

## The bet

Open and local models will keep closing the gap on closed ones. This is not proven. The test is to give both the same work and publish the dated results, including the ones that go against us.

## Open questions

- **Data format.** FlatBuffers or protobuf between machines? Agents written in other languages must be able to read it. Inside a machine, `rkyv` is a candidate.
- **Finding.** Up to how many agents does a spreading call work, and when does it need a shared directory?
- **Verification.** What happens to work whose result cannot be checked cheaply?

## License

The core is AGPL-3.0, so anyone who changes it and offers it as a service must publish those changes. The parts that others build into their own software are Apache-2.0: `kapsid` today, and the libraries for connecting to the network once they exist.
