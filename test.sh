API_HOST=https://scratch-api.aggregator.club/v1/api/auth

echo '{"USERNAME":"sadmin","PASSWORD":"sadmin"}' > /tmp/LOGIN_DATA

curl -XPOST $API_HOST/login -H "Content-Type: application/json" --data @/tmp/LOGIN_DATA -c cookies.txt -H "Origin: https://admin.aggregator.club"
JWT=$(curl -XPOST $API_HOST/login -H "Content-Type: application/json" --data @/tmp/LOGIN_DATA --referer http://localhost:3100 -c cookies.txt | jq -r .access_token)
curl -v -H "Authorization: Bearer ${JWT}" $API_HOST/users/me --referer http://localhost:3100




create table users ( id varchar(32), name varchar(30), role varchar(10));
insert into users values ( '123456', 'wpg', 'C');

API_HOST=http://qapp-api.ezq.com/api

API_HOST=http://localhost:8080/api

# http://localhost:8000/api/healthchecker
# curl http://localhost:8000/api/auth/register -H "Content-Type: application/json" -d '{"name": "value", "email": "test", "password":"pass"}' -X POST
# curl http://localhost:8000/api/auth/login -H "Content-Type: application/json" -d '{"email": "test", "password":"pass"}' -X POST
# http://localhost:8000/api/auth/register -H ""
# http://localhost:8000/api/auth/refresh


echo '{"USERNAME":"sadmin","PASSWORD":"sadmin"}' > /tmp/LOGIN_DATA

curl -v -XPOST $API_HOST/auth/register -H "Content-Type: application/json" --data @/tmp/REGISTRATION_DATA --referer http://localhost:3000
JWT=$(curl -XPOST $API_HOST/auth/login -H "Content-Type: application/json" --data @/tmp/LOGIN_DATA --referer http://localhost:3100 -c cookies.txt | jq -r .access_token)
curl -v -H "Authorization: Bearer ${JWT}" $API_HOST/users/me --referer http://localhost:3100

# This should fail as no cookie is passed
curl -v -H "Authorization: Bearer ${JWT}" $API_HOST/auth/refresh --referer http://localhost:3100

# This should successful as cookie is passed
curl -b cookies.txt  $API_HOST/auth/refresh --referer http://localhost:3100

# Test DB Route
# This should fail
curl -v http://localhost:8000/test

# After login access - should pass
API_HOST=http://localhost:8000
JWT=$(curl -XPOST $API_HOST/auth/login -H "Content-Type: application/json" --data @/tmp/LOGIN_DATA --referer http://localhost:3000 -c cookies.txt | jq -r .access_token)
curl -v -H "Authorization: Bearer ${JWT}" $API_HOST/test --referer http://localhost:3000

# Test Role (PgSQLdef.properties)
#get./test/test=select * from users
#Roles.get../test/test=S,A
curl -v -H "Authorization: Bearer ${JWT}" $API_HOST/../test/test --referer http://localhost:3100

curl -v -H "Authorization: Bearer ${JWT}" $API_HOST/../google -X POST --referer http://localhost:3000

# TODO tests
# // curl -H "Content-Type: application/json" http://localhost:3000/test 
# // curl -H "Content-Type: application/json" http://localhost:3000/test/1 -d '{"key": "value"}' -X POST
# // curl -X POST -H "Content-Type: application/json" -d '{"key": "value"}' http://127.0.0.1:3000/api/register
# // curl -X POST -H "Content-Type: application/json"  http://127.0.0.1:3000/api/register

# Test WEB LOGIN and must return JWT
#  Configuration in PgSQLdef.properties
#  login./qwebauth=select Email as UserEmail, ID as UID, Type, Name as UserName from QupUser where lower(email) = lower(@email@) and PWD = @password@ and IsActive = 'Y' and Type in ( 'Q', 'A' )
#  fields..login./qwebauth=role=TYPE,uid=UID
API_HOST=http://localhost:8080
echo '{"email":"wpg@37.com","password":"password"}' > /tmp/LOGIN_DATA
JWT=$(curl -XPOST $API_HOST/qwebauth -H "Content-Type: application/json" --data @/tmp/LOGIN_DATA --referer http://localhost:3100 | jq -r .access_token)
echo $JWT
curl -v -H "Authorization: Bearer ${JWT}" $API_HOST/api/users/me --referer http://localhost:3100

# Test MOBILE LOGIN using DEVICEID and must return JWT
#  Configuration in PgSQLdef.properties
#  login./auth=select * from DoLogin ( @DEVICEUID@ )
#  fields..login./auth=role=TYPE,uid=UID
API_HOST=http://localhost:8080
echo '{"DEVICEUID":"f6d8ddb8-a39d-471b-abbb-137a5d360816"}' > /tmp/LOGIN_DATA
JWT=$(curl -XPOST $API_HOST/auth -H "Content-Type: application/json" --data @/tmp/LOGIN_DATA --referer http://localhost:3100 | jq -r .access_token)
echo $JWT
curl -v -H "Authorization: Bearer ${JWT}" $API_HOST/api/users/me --referer http://localhost:3100

# Test QSERVICECOUNTER and QDISPLAY LOGIN using username and password and must return JWT
API_HOST=http://localhost:8080
echo '{"email":"kwchess@gmail.com","password":"password", "ACCESS":"s"}' > /tmp/LOGIN_DATA
JWT=$(curl -XPOST $API_HOST/qauth -H "Content-Type: application/json" --data @/tmp/LOGIN_DATA --referer http://localhost:3100 | jq -r .access_token)
echo $JWT
curl -v -H "Authorization: Bearer ${JWT}" $API_HOST/api/users/me --referer http://localhost:3100
