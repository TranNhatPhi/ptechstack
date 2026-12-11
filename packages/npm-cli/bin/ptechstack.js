#!/usr/bin/env node
const { runBinary } = require("../lib/runner");
runBinary("ptechstack", process.argv.slice(2));
