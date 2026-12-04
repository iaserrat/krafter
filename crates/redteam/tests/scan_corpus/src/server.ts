import express, { Request, Response } from 'express';
const app = express();

app.get('/ts', async (req: Request, res: Response) => {
  const id = req.query.id as string;
  const rows = await db.query(`select * from t where id = ${id}`);
  res.json(rows);
});

export async function load(req: Request) {
  const path = <string>req.params.path;
  return fs.readFileSync('/data/' + path);
}

class Ctl {
  async show(req: Request, res: Response) {
    const n = req.query.n;
    exec(`ls ${n}`);
  }
}
