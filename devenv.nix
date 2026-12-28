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

  # used by `ollama serve` below and by the ollama CLI in the shell
  env.OLLAMA_HOST = "127.0.0.1:11434";

  languages.rust.enable = true;

  languages.javascript = {
    enable = true;
    bun.enable = true;
  };

  processes = {
    ollama = {
      exec = "${pkgs.ollama}/bin/ollama serve";
      ready = {
        http.get = {
          port = 11434;
          path = "/";
        };
        initial_delay = 1;
        period = 2;
        timeout = 60;
      };
    };
    transformer = {
      exec = "cd ${root}/transformer && cargo run";
      ready = {
        http.get = {
          port = 3001;
          path = "/readyz";
        };
        period = 2;
      };
    };
    server = {
      exec = "cd ${root}/server && cargo run";
      ready = {
        http.get = {
          port = 3000;
          path = "/readyz";
        };
        period = 2;
      };
    };
    client = {
      exec = "cd ${root}/client && bun run dev";
      ready = {
        http.get.port = 80;
        period = 2;
      };
    };
  };

  # web UI on http://localhost:9090
  services.prometheus = {
    enable = true;
    scrapeConfigs = [
      {
        job_name = "transformer";
        scrape_interval = "15s";
        static_configs = [ { targets = [ "127.0.0.1:3001" ]; } ];
      }
    ];
  };
}
