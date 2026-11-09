include .env

create:
	diesel migration run --database-url=$(DATABASE_URL)

clean:
	sqlite3 $(DATABASE_URL) "delete from news;"

drop:
	rm -f $(DATABASE_URL)

redo:
	diesel migration redo --database-url=$(DATABASE_URL)
	
show:
	sqlite3 $(DATABASE_URL) "select * from news;"
