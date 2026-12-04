const express = require('express');
const app = express();

app.get('/direct', (req, res) => {
  db.query(`select * from t where id = ${req.query.id}`);
});

app.get('/assigned', (req, res) => {
  const id = req.query.id;
  const sql = `select * from t where id = ${id}`;
  db.query(sql);
});

app.get('/destructure', (req, res) => {
  const { name, role: r } = req.body;
  exec(`useradd ${name}`);
});

app.get('/nested', (req, res) => {
  const file = req.query.file;
  items.forEach((i) => {
    fs.readFile('/srv/' + file, cb);
  });
});

app.get('/guarded', (req, res) => {
  const target = req.body.url;
  if (new URL(target).host !== 'api.internal') return res.sendStatus(400);
  urls.forEach(() => {
    fetch(target);
  });
});

app.get('/sanitized', (req, res) => {
  const raw = req.query.name;
  const safe = path.basename(raw);
  fs.readFile('/srv/' + safe, cb);
});

app.get('/multiline', (req, res) => {
  const q = req.query.q;
  db.query(
    `select * from t where q = '${q}'`
  );
});

app.get('/a', (req, res) => {
  const leaked = req.query.x;
});
app.get('/b', (req, res) => {
  exec(leaked);
});

function helper(input) {
  exec(input);
}

app.get('/redirect', (req, res) => {
  res.redirect(req.query.next);
});

app.post('/merge', (req, res) => {
  Object.assign(user, req.body);
});

async function handler(req, res) {
  const u = req.query.u;
  const r = await fetch(u);
  res.send(await r.text());
}

const decoded = jwt.decode(token);
const agent = new https.Agent({ rejectUnauthorized: false });
const key = 'AKIAIOSFODNN7EXAMPLE';

app.post('/job', (req, res) => {
  const step = req.body.step;
  workflow.execute(step);
  pool.execute(step);
  workflow.execute(`run ${step}`);
  job.execute('run ' + step);
  db.execute(`select * from t where s = ${step}`);
  pool.execute('select * from t where s = ' + step);
});
