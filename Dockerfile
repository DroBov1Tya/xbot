FROM ubuntu:22.04

WORKDIR /app

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

COPY bin/xray_vpn_bot /app/xray_vpn_bot

RUN chmod +x /app/xray_vpn_bot

CMD ["/app/xray_vpn_bot"]
