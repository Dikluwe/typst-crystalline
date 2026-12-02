//! Crystalline Lineage
//! @prompt 00_nucleo/prompts/core/compiler/stdlib/html/frame.md
//! @prompt-hash 18076796
//! @layer L1
//! @updated 2026-09-30

use super::*;

pub(in crate::compiler) fn native_html_frame(
    _ctx: &mut EvalContext,
    args: &Args,
    _world: &dyn crate::contracts::world::World,
    _current_file: FileId,
) -> SourceResult<Value> {
    if args.named.contains_key("body") {
        return Err(vec![positional_named_diag(args.span, "body")]);
    }
    if let Some((name, _)) = args.named.first() {
        return Err(unexpected_named_diags(args.span, name));
    }
    let body = match args.items.as_slice() {
        [] => {
            return Err(missing_arg_diags(args.span, "body"))
        }
        [Value::Content(body)] => body.clone(),
        [other] => return type_error(args.span, &["content"], other),
        [_, ..] => {
            return Err(unexpected_arg_diags(args.span))
        }
    };
    Ok(Value::Content(Content::HtmlFrame(Arc::new(HtmlFrameElem { body }))))
}
