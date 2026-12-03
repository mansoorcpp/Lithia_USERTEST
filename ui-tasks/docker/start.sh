#!/bin/sh
Xvfb :99 -screen 0 600x320x24 >/dev/null 2>&1 &
sleep 1
x11vnc -display :99 -forever -shared -nopw -quiet -rfbport 5900 >/dev/null 2>&1 &
websockify --web /usr/share/novnc 6080 localhost:5900 >/dev/null 2>&1 &
exec sleep infinity
