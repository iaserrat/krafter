const { Pool } = require('pg');
const pool = new Pool();

class Store {
  find(req) {
    const q = 'select * from t where id = ' + req.query.id;
    return this.repo.execute(q);
  }
}

app.post('/step', (req, res) => {
  const step = req.body.step;
  pool.execute(step);
  db.execute(`select * from t where s = ${step}`);
  pool.execute('select * from t where s = ' + step);
});
