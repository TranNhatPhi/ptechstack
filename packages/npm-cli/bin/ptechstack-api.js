#!/usr/bin/env node
const { runBinary } = require("../lib/runner");
runBinary("ptechstack-api", process.argv.slice(2));
