export function View({ req }: Props) {
  const html = req.query.html;
  return <div dangerouslySetInnerHTML={{ __html: html }} onClick={() => eval(req.query.code)} />;
}
