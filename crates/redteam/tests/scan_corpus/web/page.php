<html>
<body>
<?php
$id = $_GET['id'];
mysqli_query($conn, "SELECT * FROM t WHERE id = $id");
?>
<p>hello</p>
<?php
function show() {
    $page = $_GET['page'];
    include(__DIR__ . "/" . $page);
}
foreach ($_POST as $key => $value) {
    mysqli_query($conn, "SELECT " . $value);
}
system("tar " . escapeshellarg($_GET['d']));
echo unserialize($_COOKIE['blob']);
?>
</body>
</html>
