// index.js — entry point, only uses greet and fetchUser
import { greet, fetchUser } from "./utils.js";

async function main() {
  const user = await fetchUser(1);
  const message = greet(user.name);
  console.log(message);
}

main();
