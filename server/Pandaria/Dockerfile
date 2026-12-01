# syntax=docker/dockerfile:1
# A third server, tried on the home server: Mists of Pandaria 5.4.8 (build 18414) with playerbots,
# from LoA-Pandaria-Playerbots, built from source. One image serves the database install, the data
# extraction, authserver and worldserver. Pinned to a commit of its `playerbot` branch;
# `PANDARIA_REF` moves it (`home-update` builds with the newest). A new install loads a release's
# database dumps (`pandaria-install`), and the worldserver's updater brings them, and any install
# after an update, forward from the SQL sources kept in the image.

ARG UBUNTU=ubuntu:24.04
ARG PANDARIA_REF=f141e25285d7f131e92973dbf7ced0c5161cc9e8

FROM ${UBUNTU} AS build
ARG PANDARIA_REF
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
        build-essential g++-13 cmake git ca-certificates libmysqlclient-dev libssl-dev zlib1g-dev libbz2-dev \
        libreadline-dev libboost-all-dev \
    && rm -rf /var/lib/apt/lists/*
RUN git init -q /src && cd /src && git remote add origin https://github.com/1LineAtaTime/LoA-Pandaria-Playerbots.git \
    && git fetch -q --depth 1 origin ${PANDARIA_REF} && git checkout -q FETCH_HEAD
# Detour defines its non-virtual dtQueryFilter::passFilter `inline` in the .cpp, which the playerbots'
# navmesh reach check calls from another file: MSVC links that, GCC does not. Made an ordinary one.
RUN sed -i 's/^inline bool dtQueryFilter::passFilter(/bool dtQueryFilter::passFilter(/' \
        /src/dep/recastnavigation/Detour/Source/DetourNavMeshQuery.cpp \
    && grep -q '^bool dtQueryFilter::passFilter(' /src/dep/recastnavigation/Detour/Source/DetourNavMeshQuery.cpp
# `worldserver -u` (`--update-databases-only`) is declared but ignored: it starts the whole world.
# Made to stop once the databases are open and updated, as in TrinityCore, for `home-update`.
RUN perl -0pi -e 's/(std::shared_ptr<void> dbHandle\(nullptr, \[\]\(void\*\) \{ StopDB\(\); \}\);(\r?)\n)/$1    if (vm.count("update-databases-only"))$2\n        return 0;$2\n/' /src/src/server/worldserver/Main.cpp \
    && grep -q 'if (vm.count("update-databases-only"))' /src/src/server/worldserver/Main.cpp
# The objects stay in a build cache, so a change rebuilds only what it touches. JOBS leaves the
# machine's other servers some cores.
ARG JOBS=6
RUN --mount=type=cache,target=/build,id=pandaria-build \
    cmake -S /src -B /build -DCMAKE_BUILD_TYPE=Release -DCMAKE_C_COMPILER=gcc-13 -DCMAKE_CXX_COMPILER=g++-13 \
        -DTOOLS=1 -DELUNA=0 -DCMAKE_INSTALL_PREFIX=/opt/pandaria \
    && cmake --build /build -j"${JOBS}" && cmake --install /build

FROM ${UBUNTU}
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends \
        ca-certificates curl unzip mysql-client libmysqlclient21 libssl3t64 zlib1g libbz2-1.0 libreadline8t64 \
        libboost-all-dev \
    && rm -rf /var/lib/apt/lists/*
COPY --from=build /opt/pandaria /opt/pandaria
# The SQL sources the worldserver's updater reads, laid out as the source tree (`SourceDirectory`).
COPY --from=build /src/sql /opt/pandaria/src/sql
COPY --from=build /src/modules/mod_playerbots/data/sql /opt/pandaria/src/modules/mod_playerbots/data/sql
COPY --from=build /src/modules/mod_playerbots/config/playerbots.conf.dist /opt/pandaria/etc/playerbots.conf.dist
COPY pandaria-install /usr/local/bin/

# The configs, from each `.dist`: the databases at `database`, the data at /data, logs at /logs,
# no console (no terminal in a container), SOAP for the launcher's commands, inside the network, and
# the updater on for all four databases (1 auth, 2 characters, 4 world, 8 playerbots): at each start
# it applies the SQL updates a database lacks, so an image newer than the database brings it forward.
# Its `sql.updates` lines are logged at info, which the default root logger (errors only) drops, so
# an update's log names each file it applies and each database's summary.
# The playerbots module reads its config from the working directory, bin.
RUN cd /opt/pandaria/etc \
    && db='s#"127\.0\.0\.1;3306;[^;]*;[^;]*;\([a-z_]*\)"#"database;3306;pandaria;pandaria;\1"#' \
    && sed -e "$db" -e 's#^DataDir = .*#DataDir = "/data"#' -e 's#^LogsDir = .*#LogsDir = "/logs"#' \
        -e 's#^Console\.Enable = .*#Console.Enable = 0#' -e 's#^SOAP\.IP = .*#SOAP.IP = "0.0.0.0"#' \
        -e 's#^SourceDirectory *=.*#SourceDirectory = "/opt/pandaria/src"#' \
        -e 's#^MySQLExecutable *=.*#MySQLExecutable = "/usr/bin/mysql"#' \
        -e 's#^Updates\.EnableDatabases *=.*#Updates.EnableDatabases = 15#' \
        -e '/^Logger\.sql\.sql=/a Logger.sql.updates=3,Console Server' \
        worldserver.conf.dist > worldserver.conf \
    && sed -e "$db" -e 's#^LogsDir = .*#LogsDir = "/logs"#' authserver.conf.dist > authserver.conf \
    && cp playerbots.conf.dist playerbots.conf && ln -s ../etc/playerbots.conf ../bin/playerbots.conf \
    && grep -q '^DataDir = "/data"' worldserver.conf && grep -q 'database;3306;pandaria;pandaria;world' worldserver.conf \
    && grep -q 'database;3306;pandaria;pandaria;auth' authserver.conf \
    && grep -q 'database;3306;pandaria;pandaria;playerbots' worldserver.conf \
    && grep -q '^SourceDirectory = "/opt/pandaria/src"' worldserver.conf && grep -q '^Updates.EnableDatabases = 15' worldserver.conf \
    && grep -q '^MySQLExecutable = "/usr/bin/mysql"' worldserver.conf \
    && grep -q '^Logger.sql.updates=3,Console Server' worldserver.conf

ARG PANDARIA_REF
LABEL hearthside.pandaria.ref=${PANDARIA_REF}

WORKDIR /opt/pandaria/bin
