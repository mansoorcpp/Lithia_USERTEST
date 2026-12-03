FROM rust:1-trixie

RUN apt-get update && apt-get install -y --no-install-recommends \
    git vim libgtk-3-dev xvfb x11vnc novnc websockify procps fonts-dejavu-core \
    && rm -rf /var/lib/apt/lists/* \
    && rustup component add rustfmt

ENV CARGO_TARGET_DIR=/target DISPLAY=:99
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src/lib.rs src/ui.rs ./src/
RUN mkdir src/bin \
    && echo 'fn main() { let _ = reqwest::Client::new(); ui_tasks::ui::run("warm-up", |_| {}); }' > src/bin/warmup.rs \
    && cargo build --bin warmup \
    && rm -rf /app/*

COPY docker/start.sh /usr/local/bin/start-desktop
EXPOSE 6080
CMD ["start-desktop"]
