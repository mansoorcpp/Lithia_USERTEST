#!/bin/sh
set -e
cd "$(dirname "$0")"
IMAGE=lithia-ui-tasks
NAME=lithia-ui-tasks
URL="http://localhost:6080/vnc.html?autoconnect=1&resize=scale&reconnect=1"

start() {
    docker image inspect $IMAGE >/dev/null 2>&1 || docker build -t $IMAGE .
    if [ -z "$(docker ps -q -f name=^$NAME\$)" ]; then
        docker rm -f $NAME >/dev/null 2>&1 || true
        docker run -d --name $NAME -p 6080:6080 -v "$PWD":/app -v lithia-ui-target:/target $IMAGE >/dev/null
    fi
    echo "The app window shows up here: $URL"
}

case "$1" in
    build) docker build -t $IMAGE . ;;
    run)
        case "$2" in 1|2|3) ;; *) echo "usage: ./run.sh run 1|2|3"; exit 1 ;; esac
        start
        docker exec $NAME pkill -f /target/debug/b >/dev/null 2>&1 || true
        docker exec -it $NAME cargo run --bin b$2
        ;;
    stop) docker rm -f $NAME ;;
    clean)
        docker rm -f $NAME >/dev/null 2>&1 || true
        docker volume rm lithia-ui-target >/dev/null 2>&1 || true
        docker rmi $IMAGE
        ;;
    *) echo "usage: ./run.sh build | run 1|2|3 | stop | clean" ;;
esac
