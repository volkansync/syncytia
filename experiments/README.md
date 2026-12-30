# Experiments

## Finding an agent by what it can do

**Question.** Can an agent be found by describing the job, without knowing its name or address?

**Method.** [capability_search.py](capability_search.py) compares one request with five agent descriptions, two of them relevant. The margin is the score of the best relevant agent minus the score of the best irrelevant one. A small margin means a job could go to the wrong agent.

**Result**, 30 December 2026:

| Model | Margin, plain text | Margin, with the model's own prefix |
|---|---|---|
| `embeddinggemma:300m-qat-q8_0` | +0.391 | +0.469 |
| `qwen3-embedding:0.6b` | +0.305 | +0.314 |

Both models ranked the two relevant agents first in every run.

**Limits.** One request and five agents cannot tell which model is better, and margins from different models are not on the same scale. The irrelevant agents are also easy to tell apart. A real test needs many requests and agents with similar abilities.

To repeat it, start [Ollama](https://ollama.com) with both models installed:

```sh
python3 experiments/capability_search.py
```
