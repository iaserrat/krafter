from flask import Flask, request, redirect
import subprocess, pickle, requests

app = Flask(__name__)

@app.route("/q")
def q():
    uid = request.args['id']
    cursor.execute(f"select * from users where id = {uid}")

@app.route("/cmd")
def cmd():
    name = request.args.get('name')
    full = "ls " + name
    subprocess.call(full, shell=True)

@app.get("/items")
def items(item_id: str, limit: int = 10):
    return db.execute(f"select * from t where id = {item_id}")

def helper(uid):
    return db.execute(f"select * from t where id = {uid}")

@app.route("/fetch")
def fetch():
    target = request.args.get('url')
    if not is_safe_url(target):
        abort(400)
    return requests.get(target)

@app.route("/load")
def load():
    return pickle.loads(request.data)

@app.route("/tpl")
def tpl():
    t = request.args['t']
    return render_template_string(t)

class View:
    def post(self, request):
        data = request.POST.get('x')
        os.system("echo " + data)
