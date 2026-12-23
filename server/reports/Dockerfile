FROM rust:1-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /src/target/release/forge-reports /forge-reports
USER 65532:65532
EXPOSE 8080
ENTRYPOINT ["/forge-reports"]
