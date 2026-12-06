{
  perSystem =
    {
      config,
      self',
      pkgs,
      ...
    }:
    let
      formatters = builtins.attrValues config.treefmt.build.programs;
      hooks = config.pre-commit.settings.enabledPackages;
      packages = with self'.packages; [
        rust-analyzer
        stdenv.cc
        cargo
        rustc
        typst
        git
        act
      ];
    in
    rec {
      devShells.default = self'.packages.default.overrideAttrs (old: {
        inherit (config.pre-commit) shellHook;
        nativeBuildInputs = (builtins.concatLists [
          (old.nativeBuildInputs or [ ])
          formatters
          packages
          hooks
        ]);
      });
    };
}
