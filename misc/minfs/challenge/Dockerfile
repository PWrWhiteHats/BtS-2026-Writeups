FROM scratch

WORKDIR /bin

COPY ./bash bash
COPY ./socat socat
COPY /output /flag

EXPOSE 1337
CMD ["/bin/socat", "-v", "TCP-LISTEN:1337,reuseaddr,fork", "EXEC:/bin/bash"]
