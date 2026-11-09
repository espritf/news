{ pkgs, ... }:

{
  packages = [
    pkgs.diesel-cli
    pkgs.openssl
    pkgs.pkg-config
    pkgs.sqlite
    pkgs.rust-analyzer
    pkgs.sqls
  ];

  # onig_sys vendors an old oniguruma C source that fails to compile under
  # GCC's C23 default (gnu23 rejects the loose function-pointer initializers
  # in st.c). Force the older standard for all C deps built via the cc crate.
  # env.CFLAGS = "-std=gnu17";

  # Load .env and .env.local into the shell so tools started from it (e.g. sqls
  # in nvim) see DATABASE_URL. Values in .env.local override values in .env.
  dotenv.enable = true;
  dotenv.filename = [ ".env" ".env.local" ];

  languages.rust = {
    enable = true;
  };

  scripts.server.exec = ''
    cargo run
  '';
}
