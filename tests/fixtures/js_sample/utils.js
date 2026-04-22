// utils.js — greet and fetchUser are imported in index.js.
//             formatDate, retryFetch, and buildQuery are DEAD CODE.

/** Used in index.js — should NOT be flagged. */
export function greet(name) {
  return `Hello, ${name}!`;
}

/** Used in index.js — should NOT be flagged. */
export async function fetchUser(id) {
  return { id, name: "Alice" };
}

/** DEAD CODE — was used in a deleted dashboard module. */
export function formatDate(date) {
  return new Date(date).toLocaleDateString("en-US");
}

/** DEAD CODE — old retry helper, never wired up after refactor. */
export async function retryFetch(url, retries = 3) {
  for (let i = 0; i < retries; i++) {
    try {
      const res = await fetch(url);
      if (res.ok) return res.json();
    } catch (e) {
      if (i === retries - 1) throw e;
    }
  }
}

/** DEAD CODE — query builder leftover from removed search feature. */
export function buildQuery(params) {
  return Object.entries(params)
    .map(([k, v]) => `${encodeURIComponent(k)}=${encodeURIComponent(v)}`)
    .join("&");
}
