#!/usr/bin/env python3
"""Compare two embedding models on finding an agent by what it can do.

Both models expect instructions around the text, so each one is measured
twice: on plain text and with its own recommended prefix.

Margin = best relevant agent - best irrelevant agent. A small margin means
a real network could route the job to the wrong agent.

Usage: python3 experiments/capability_search.py
"""
import json
import math
import urllib.error
import urllib.request

AGENTS = [
    "command line tool that detects leaked national IDs and IBANs",
    "proxy server that masks personal data in text",
    "build agent that compiles and tests Rust code",
    "restaurant bot that orders pizza",
    "agent that makes micropayments between crypto wallets",
]
QUERY = "I need to check whether someone's identity number has leaked"
RELEVANT = {0, 1}

TASK = ("Given a capability request from an AI agent, retrieve the "
        "descriptions of agents that provide that capability")

# model -> (query format, document format)
PREFIXED = {
    "embeddinggemma:300m-qat-q8_0": (
        lambda q: f"task: search result | query: {q}",
        lambda d: f"title: none | text: {d}",
    ),
    "qwen3-embedding:0.6b": (
        lambda q: f"Instruct: {TASK}\nQuery: {q}",
        lambda d: d,
    ),
}
PLAIN = (lambda q: q, lambda d: d)


def embed(model, texts):
    request = urllib.request.Request(
        "http://localhost:11434/api/embed",
        data=json.dumps({"model": model, "input": texts}).encode(),
        headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(request, timeout=180) as response:
        return json.load(response)["embeddings"]


def cosine(a, b):
    dot = sum(x * y for x, y in zip(a, b))
    return dot / (math.hypot(*a) * math.hypot(*b))


def measure(model, formats):
    format_query, format_document = formats
    *agents, query = embed(
        model, [format_document(a) for a in AGENTS] + [format_query(QUERY)])
    scores = [cosine(query, agent) for agent in agents]
    order = sorted(range(len(AGENTS)), key=scores.__getitem__, reverse=True)
    margin = (max(scores[i] for i in RELEVANT)
              - max(s for i, s in enumerate(scores) if i not in RELEVANT))
    return scores, order, margin


print(f"query: {QUERY}")
for model, prefixed in PREFIXED.items():
    for name, formats in (("plain", PLAIN), ("prefixed", prefixed)):
        try:
            scores, order, margin = measure(model, formats)
        except urllib.error.HTTPError as error:
            print(f"\n{model}: {error}. Is it installed? ollama pull {model}")
            break
        correct = set(order[:len(RELEVANT)]) == RELEVANT
        print(f"\n{model}, {name}: margin {margin:+.3f}, "
              f"ranking {'correct' if correct else 'wrong'}")
        for i in order:
            print(f"  {'*' if i in RELEVANT else ' '} {scores[i]:.3f}  {AGENTS[i]}")
