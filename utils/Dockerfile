FROM alpine:3.23

ARG SERVICE_VERSION
ENV SERVICE_VERSION=$SERVICE_VERSION

# Listen on all interfaces so published ports reach the server
ENV APP__APP_METADATA__HOST=0.0.0.0

WORKDIR /project

# Dependencies:
RUN apk add --no-cache \
    libstdc++ \
    tzdata \
    libx11 \
    libxrender \
    libxext \
    libssl3 \
    ca-certificates

# Create logs directory
RUN mkdir -p ./logs

# Ensure this matches the output location in the Makefile
COPY ./build/app ./app
COPY ./etc/cfg etc/cfg

CMD [ "./app" ]
