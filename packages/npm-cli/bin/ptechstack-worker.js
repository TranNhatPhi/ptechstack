#!/usr/bin/env node
const { runBinary } = require("../lib/runner");
runBinary("ptechstack-worker", process.argv.slice(2));
