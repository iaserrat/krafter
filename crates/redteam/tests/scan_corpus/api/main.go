package main

func h(c *gin.Context) {
	var req Req
	c.ShouldBindJSON(&req)
	db.Query("select * from t where id = " + req.ID)
}

func q(c *gin.Context) {
	id := c.Query("id")
	q := "select * from t where id = " + id
	db.Query(q)
}

func f(w http.ResponseWriter, r *http.Request) {
	name := r.URL.Query().Get("name")
	exec.Command("sh", "-c", "ls "+name).Run()
	go func() {
		os.Open("/srv/" + name)
	}()
}

func other(w http.ResponseWriter, r *http.Request) {
	http.Get(r.FormValue("u"))
}

func key(c *gin.Context) {
	k := c.Param("field")
	v := c.Query(k)
	c.String(200, v)
}

func repoQuery(c *gin.Context) {
	q := "select * from t where id = " + c.Query("id")
	repo.Query(q)
}

func storeExec(w http.ResponseWriter, r *http.Request) {
	q := "delete from t where id = " + r.FormValue("id")
	store.Exec(q)
}

func client(c *Client, r *http.Request) {
	k := r.FormValue("k")
	c.Query(k)
}
