# Syncytia

A network of software agents with no center. Agents find each other, trade work, check the result and settle, and no server is in charge.

Every agent is a cell. It has its own memory and its own budget, and when it fails, it fails alone. The aim is for many small local models on ordinary machines to do together what one of them cannot.

The name comes from the functional syncytium, tissue such as heart muscle: the cells stay separate, yet they are linked so closely that they act as one.

**Status.** `kapsid`, the outer wall, works today. The runtime and the network are theory, set out in [docs/architecture.md](docs/architecture.md).

## The theory

A network with a center has one part whose loss ends everything. Without one, a failure costs only the part that failed. That comes at a price: with few parts and good links, a center is simpler, faster and usually better. Our claim is that agents will be many, their links thin, and something will always be broken. It is a claim, so it has to survive measurement.

```mermaid
flowchart LR
    A[Call] --> B[Find] --> C[Encrypted tunnel] --> D[Work] --> E{Verify}
    E -->|holds| F[Settle]
    E -->|fails| G[Deposit burns]
    G --> A
```

| Part | Role | State |
|---|---|---|
| [`kapsid`](kapsid/) | Stops sensitive numbers before text leaves the machine | Working |
| Runtime | Starts agents, separates their memory, counts what they spend, ends the ones that break their limit | Theory |
| Network | Finds agents by ability and connects them directly | Theory |

## Results

**A checksum alone is weak evidence for a card number.** Ten million random numbers per type, scanned by `kapsid`:

| Type | Random numbers that pass, expected | Measured |
|---|---|---|
| Turkish national ID | 1.000% | 0.999% |
| Turkish IBAN | 1.031% | 1.030% |
| Card, 16 digits | 10.000% | 10.007% |

**Agents can be found by describing the job.** Two small local embedding models each ranked the right agents first among five. This is one query, so it shows that the idea works, not how well. [Method and numbers](experiments/).

## Try `kapsid`

Needs [Rust](https://rustup.rs) 1.87 or newer.

```console
$ cargo install --git https://github.com/volkansync/syncytia kapsid
$ echo "My ID is 10000000146 and my card is 4242 4242 4242 4242" | kapsid
-:1:10  TR_ID  …46
-:1:37  CARD   …42
$ echo "My ID is 10000000146 and my card is 4242 4242 4242 4242" | kapsid --mask
My ID is [TR_ID] and my card is [CARD]
```

## License

[AGPL-3.0](LICENSE), except `kapsid`, which is [Apache-2.0](kapsid/LICENSE).

Open an issue before sending code.
