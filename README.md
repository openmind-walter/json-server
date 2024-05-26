sample test.response template

```
[ { "abcd": "def", "marketId": "{{mid}}", "resp_code": {{response_code}} }]
```

Based on the endpoint path ( in the below example it is /test ), the response file will be read and all values within {{<variable_name>}} will be replaced with the value of the corresponding variable name if present query or body. If both has the variable name, then the body's value will be considered.

```
# with debug query parameter
curl -H "Content-Type: application/json" -XGET 'http://localhost:8080/test?mid=123&debug=Y' -d '{"response_code": 200}'
{"body":{"response_cde":200},"query_params":{"debug":"","mid":"123"},"results":"[ { \"abcd\": \"def\", \"marketId\": \"123\", \"resp_code\":  }]"}

# without debug query parameter
curl -H "Content-Type: application/json" -XGET 'http://localhost:8080/test?mid=123' -d '{"response_code": 200}'
[ { "abcd": "def", "marketId": "123", "resp_code": 200 }]
```

```
# Get list of paths configured
curl -vvv http://localhost:8080/paths
```
