# q3query

simple tool for querying master/game servers using the quake 3 or similiar protocols (dpmaster, cod etc).  
includes parsing for multi-packet getserversResponse, note that getservers requests will wait the full timeout before returning results.

## usage

q3query [adddress] [command] [optional: timeout]

- address: ip/hostname:port of the server to query
- command: getservers, getstatus, getinfo.. what ever the server supports
- timeout: optional timeout in seconds (default 3)
