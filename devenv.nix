{ pkgs, config, ... }:

let
  root = config.devenv.root;
in
{
  packages = [
    # Rust services
    pkgs.diesel-cli
    pkgs.openssl
    pkgs.pkg-config
    pkgs.sqlite
    pkgs.rust-analyzer
    pkgs.sqls
    pkgs.ollama

    # Client
    pkgs.svelte-language-server
    pkgs.typescript-language-server
    pkgs.vscode-langservers-extracted
  ];

  languages.rust.enable = true;

  languages.javascript = {
    enable = true;
    bun.enable = true;
  };

  # `devenv up` starts all long-running services. Each service loads its own
  # .env with dotenv_flow from the current directory, so run it from there.
  # The aggregator is a CLI: run its commands by hand from aggregator/.
  processes = {
    # we use global ollama for now, but you can also run it in devenv with the following config:
    # ollama = {
    #   exec = "OLLAMA_HOST=127.0.0.1:11433 ${pkgs.ollama}/bin/ollama serve";
    #   ready = {
    #     http.get = {
    #       port = 11433;
    #       path = "/";
    #     };
    #     initial_delay = 1;
    #     period = 2;
    #     timeout = 60;
    #   };
    # };
    transformer.exec = "cd ${root}/transformer && cargo run";
    server.exec = "cd ${root}/server && cargo run";
    client.exec = "cd ${root}/client && bun run dev";
  };
}
