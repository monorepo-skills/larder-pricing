FROM rust:1.83 AS build
WORKDIR /src
COPY . .
RUN cargo build --release -p pricing-service

FROM gcr.io/distroless/cc-debian12
COPY --from=build /src/target/release/pricing-service /pricing-service
EXPOSE 8080
ENTRYPOINT ["/pricing-service"]
