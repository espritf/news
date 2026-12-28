create-translator:
	ollama show translator >/dev/null 2>&1 || ollama create translator -f Modelfile

create-summarizer:
	ollama show summarizer >/dev/null 2>&1 || ollama create summarizer -f Modelfile.summarizer

create-digester:
	ollama show digester >/dev/null 2>&1 || ollama create digester -f Modelfile.digester

create-embedder:
	ollama show embeddinggemma >/dev/null 2>&1 || ollama pull embeddinggemma

build: create-translator create-summarizer create-embedder

bench: create-translator create-summarizer create-digester
	cargo test --release bench -- --ignored --nocapture
