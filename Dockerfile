# pokemon-generator: one Rust binary serving the page, the API and sprite images, with the
# page's files built in. pipeline-templates' web-app suite builds it, runs `--self-test` in
# it, and pins it in k8s/values.yaml.
FROM artifacts.home.romaine.life/dockerhub/library/rust:1.99-trixie@sha256:8a4e90c7946b74626488b1446f712c0fe0ed1a596cbd3d871684bc9c5433ae07 AS build
# Crates through Artifact Keeper's cache, as every download at home goes.
RUN printf '[source.crates-io]\nreplace-with = "home"\n\n[source.home]\nregistry = "sparse+https://artifacts.home.romaine.life/cargo/crates/"\n' \
    > "$CARGO_HOME/config.toml"
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY web/static ./web/static
# The release this build is (the web-app suite passes the tag), shown in the page's footer and
# put in the page's addresses so browsers never keep an older release's answers.
ARG APP_VERSION=dev
# Our crates on Forgejo (logline, Cargo.lock's git sources) ask for a sign-in even to read: git
# fetches them with the job's ci-repo-read token, which the suite passes as the BuildKit secret
# forgejo-git, a git config file mounted for this step alone and never in a layer
# (pipeline-templates suites/README.md, A private repository in an image). Built by hand, give
# it `--secret id=forgejo-git,src=<a git config signing in to Forgejo>`.
# Cargo's downloads and target folder are BuildKit cache mounts, which the runner's Docker keeps
# between builds (PIPT-110): this step changes on every release (its version), and with them a
# build recompiles only what changed, not every dependency. They are this repository's own
# (their ids) and one build's at a time (locked). The binary is copied out, since a cache mount
# isn't part of the image.
RUN --mount=type=secret,id=forgejo-git,target=/root/.gitconfig \
    --mount=type=cache,id=pokemon-generator-cargo-registry,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,id=pokemon-generator-cargo-git,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=pokemon-generator-target,target=/src/target,sharing=locked \
    APP_VERSION="$APP_VERSION" CARGO_NET_GIT_FETCH_WITH_CLI=true \
    cargo build --release --locked --bin pokemon-generator \
    && cp target/release/pokemon-generator /usr/local/bin/pokemon-generator

FROM artifacts.home.romaine.life/dockerhub/library/debian:trixie-slim@sha256:a72b4433de1cf7d6bae0c4cee74d0547f58601a643b3375f070c51600d63b6b2
COPY --from=build /usr/local/bin/pokemon-generator /usr/local/bin/pokemon-generator
EXPOSE 8080
# The pod runs as 65532 (k8s/templates/deployment.yaml), the user the Go image's distroless
# base named nonroot.
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/pokemon-generator"]
