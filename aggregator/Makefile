include .env

DB_PATH := $(patsubst sqlite://%,%,$(DATABASE_URL))

create:
	test -f $(DB_PATH) || (mkdir -p var && diesel migration run --database-url=$(DATABASE_URL))

clean:
	sqlite3 $(DB_PATH) 'delete from items'

drop:
	rm -f $(DB_PATH)

reset-republish:
	sqlite3 $(DB_PATH) 'update items set published_id = null, duplicate_of = null'

show:
	sqlite3 $(DB_PATH) 'select * from items'

build: create
