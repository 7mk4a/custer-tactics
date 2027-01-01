# Build from the folder above: docker build -f server/Dockerfile -t custer-community .
FROM rust:1-slim AS build
WORKDIR /src
COPY . .
RUN cd server && cargo build --release
FROM debian:stable-slim
COPY --from=build /src/server/target/release/custer-community /usr/local/bin/
ENV LISTEN=0.0.0.0:8095 DATA_FILE=/data/community.txt
VOLUME /data
CMD ["custer-community"]
