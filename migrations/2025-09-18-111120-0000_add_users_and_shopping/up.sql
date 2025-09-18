-- Your SQL goes here
CREATE TABLE "users" (
    "name" TEXT NOT NULL PRIMARY KEY ,
    "age" INTEGER NOT NULL
);

CREATE TABLE "shopping" (
    "id" INTEGER PRIMARY KEY AUTOINCREMENT,
    "product" TEXT NOT NULL ,
    "price" INTEGER NOT NULL ,
    "user_name" TEXT NOT NULL ,
    FOREIGN KEY (user_name) REFERENCES users(name) ON DELETE CASCADE
);




