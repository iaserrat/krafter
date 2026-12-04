<?php
class Ctl {
    public function save() {
        $name = $_POST['name'];
        $cmd = "useradd " . $name;
        exec($cmd);
    }
    public function view() {
        parse_str($_SERVER['QUERY_STRING'], $params);
        header("Location: " . $params['next']);
    }
    public function hash($password) {
        return md5($password);
    }
}
