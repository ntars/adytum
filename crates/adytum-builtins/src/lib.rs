//! Operators and built-in function library for Adytum (M3 seed).
//!
//! M2 ships a first slice of the builtin table (constructors, queries,
//! elementwise math, reductions, strings, casts) plus display formatting so
//! the VM can run real scripts. Functions not listed here are reported as
//! unavailable until their milestone lands.

use adytum_core::{
    CellArray, CharArray, Complex, ComplexArray, Dims, IntArray, IntKind, LogicalArray,
    NumericArray, Promoted, SingleArray, StructArray, Value, promote_binary, rt_error,
};

pub mod audio;
pub mod display;
pub mod extra;
pub mod fft;
pub mod font;
pub mod graphics;
pub mod help;
/// Self-authored baseline JPEG encoder/decoder.
pub mod jpeg;
pub mod json;
pub mod strings;
pub mod video;
pub mod web;
pub mod xlsx;
pub mod xml;

/// One builtin call result: requested outputs plus any text for the console.
#[derive(Debug, Clone, PartialEq)]
pub struct BuiltinResult {
    /// Output values (at least one entry, even when `nout` is 0 the caller
    /// ignores it).
    pub values: Vec<Value>,
    /// Text emitted to the console (`disp`, `fprintf`).
    pub text: String,
}

/// Returns `true` when `name` is in the builtin table.
pub fn is_builtin(name: &str) -> bool {
    builtin_names().contains(&name)
}

/// All builtin names implemented in this slice.
pub fn builtin_names() -> &'static [&'static str] {
    &[
        "zeros",
        "ones",
        "eye",
        "linspace",
        "colon",
        "diag",
        "reshape",
        "repmat",
        "size",
        "numel",
        "length",
        "ndims",
        "isempty",
        "isscalar",
        "isvector",
        "isrow",
        "iscolumn",
        "isnan",
        "isinf",
        "isfinite",
        "class",
        "isequal",
        "isnumeric",
        "isreal",
        "islogical",
        "ischar",
        "iscell",
        "isstruct",
        "isobject",
        "ishandle",
        "isgraphics",
        "abs",
        "sqrt",
        "exp",
        "log",
        "log2",
        "log10",
        "floor",
        "ceil",
        "round",
        "fix",
        "sign",
        "real",
        "imag",
        "conj",
        "angle",
        "complex",
        "sin",
        "cos",
        "tan",
        "mod",
        "rem",
        "sum",
        "prod",
        "cumsum",
        "min",
        "max",
        "mean",
        "find",
        "deal",
        "disp",
        "fprintf",
        "sprintf",
        "num2str",
        "int2str",
        "double",
        "single",
        "logical",
        "char",
        "int8",
        "int16",
        "int32",
        "int64",
        "uint8",
        "uint16",
        "uint32",
        "uint64",
        "error",
        "pi",
        "true",
        "false",
        "Inf",
        "inf",
        "NaN",
        "nan",
        "eps",
        "nargin",
        "nargout",
        "any",
        "all",
        "nnz",
        "sort",
        "sortrows",
        "unique",
        "ismember",
        "setdiff",
        "union",
        "intersect",
        "erf",
        "erfc",
        "gammaln",
        "nthroot",
        "idivide",
        "factor",
        "factorial",
        "nchoosek",
        "primes",
        "isprime",
        "isprop",
        "gcd",
        "lcm",
        "hypot",
        "atan2",
        "power",
        "asin",
        "acos",
        "atan",
        "sinh",
        "cosh",
        "tanh",
        "cat",
        "horzcat",
        "vertcat",
        "flip",
        "fliplr",
        "flipud",
        "rot90",
        "circshift",
        "permute",
        "ipermute",
        "squeeze",
        "tril",
        "typecast",
        "swapbytes",
        "triu",
        "logspace",
        "meshgrid",
        "ndgrid",
        "strcmp",
        "strcmpi",
        "strncmp",
        "strncmpi",
        "strcat",
        "strrep",
        "strfind",
        "strsplit",
        "jsonencode",
        "jsondecode",
        "webread",
        "websave",
        "urlread",
        "urlwrite",
        "xmlread",
        "xmlwrite",
        "xlsxwrite",
        "xlsxread",
        "sheetnames",
        "figure",
        "gcf",
        "findobj",
        "clf",
        "plot",
        "hold",
        "ishold",
        "cla",
        "grid",
        "title",
        "xlabel",
        "ylabel",
        "scatter",
        "bar",
        "hist",
        "subplot",
        "legend",
        "axis",
        "xlim",
        "ylim",
        "loglog",
        "semilogx",
        "semilogy",
        "stem",
        "stairs",
        "area",
        "barh",
        "errorbar",
        "contour",
        "contourf",
        "imagesc",
        "pcolor",
        "colormap",
        "colorbar",
        "caxis",
        "clim",
        "text",
        "line",
        "rectangle",
        "annotation",
        "set",
        "get",
        "gco",
        "zlim",
        "tiledlayout",
        "nexttile",
        "heatmap",
        "fill",
        "patch",
        "quiver3",
        "peaks",
        "sphere",
        "cylinder",
        "plotmatrix",
        "shading",
        "lighting",
        "view",
        "box",
        "zlabel",
        "yyaxis",
        "plot3",
        "surf",
        "mesh",
        "sgtitle",
        "drawnow",
        "close",
        "more",
        "echo",
        "diary",
        "contour3",
        "quiver",
        "scatter3",
        "slice",
        "surf3",
        "histogram",
        "histogram2",
        "boxplot",
        "surfc",
        "meshc",
        "waterfall",
        "ribbon",
        "trisurf",
        "bar3",
        "hist3",
        "stem3",
        "compass",
        "feather",
        "polarplot",
        "pie",
        "pie3",
        "imread",
        "imwrite",
        "imshow",
        "loadlibrary",
        "calllib",
        "libisloaded",
        "unloadlibrary",
        "gca",
        "saveas",
        "print",
        "exportgraphics",
        "strjoin",
        "strtrim",
        "system",
        "unix",
        "audioread",
        "audiowrite",
        "getframe",
        "strtok",
        "strjust",
        "isvarname",
        "gpuArray",
        "gather",
        "isgpuarray",
        "gpuDeviceCount",
        "gpuDevice",
        "maxNumCompThreads",
        "cummax",
        "cummin",
        "movmean",
        "movsum",
        "histc",
        "issorted",
        "blkdiag",
        "groupsummary",
        "innerjoin",
        "outerjoin",
        "perms",
        "blanks",
        "deblank",
        "upper",
        "lower",
        "isspace",
        "isletter",
        "isdigit",
        "str2double",
        "mat2str",
        "dec2bin",
        "bin2dec",
        "dec2hex",
        "hex2dec",
        "cell",
        "mat2cell",
        "num2cell",
        "cell2mat",
        "struct",
        "fieldnames",
        "isfield",
        "getfield",
        "setfield",
        "rmfield",
        "orderfields",
        "cell2struct",
        "struct2cell",
        "exist",
        "pwd",
        "cd",
        "filesep",
        "fullfile",
        "which",
        "path",
        "addpath",
        "rmpath",
        "sscanf",
        "fscanf",
        "strings",
        "strvcat",
        "bitcmp",
        "bitshift",
        "bitxor",
        "bitor",
        "bitand",
        "nextpow2",
        "toeplitz",
        "mode",
        "validateattributes",
        "mustBeScalarOrEmpty",
        "mustBeReal",
        "mustBeFinite",
        "mustBeNumeric",
        "mustBeMember",
        "mustBeInteger",
        "mustBeNonnegative",
        "mustBePositive",
        "nonzeros",
        "issparse",
        "full",
        "spdiags",
        "speye",
        "sparse",
        "width",
        "height",
        "istable",
        "tempname",
        "magic",
        "replaceBetween",
        "erase",
        "pad",
        "cellstr",
        "table",
        "isfile",
        "isfolder",
        "isabsolute",
        "clc",
        "pause",
        "beep",
        "dir",
        "mkdir",
        "rmdir",
        "delete",
        "copyfile",
        "movefile",
        "table2array",
        "array2table",
        "dbstack",
        "inputname",
        "evalc",
        "intmin",
        "intmax",
        "realmin",
        "realmax",
        "string",
        "char",
        "isstring",
        "strlength",
        "contains",
        "startsWith",
        "endsWith",
        "regexp",
        "regexpi",
        "regexprep",
        "replace",
        "split",
        "join",
        "extractBetween",
        "i",
        "j",
        "xor",
        "and",
        "or",
        "not",
        "ismatrix",
        "isequaln",
        "str2func",
        "func2str",
        "cumprod",
        "diff",
        "median",
        "std",
        "var",
        "inv",
        "det",
        "rank",
        "trace",
        "norm",
        "cond",
        "pinv",
        "null",
        "orth",
        "lu",
        "qr",
        "chol",
        "eig",
        "hess",
        "schur",
        "qz",
        "svd",
        "gsvd",
        "kron",
        "charpoly",
        "sqrtm",
        "fft",
        "ifft",
        "fft2",
        "ifft2",
        "fftn",
        "ifftn",
        "video_reader_probe",
        "video_reader_frame",
    ]
}

/// Effective dimensions: categorical structs behave as arrays of their Values cell.
fn effective_dims(value: &Value) -> Dims {
    if let Value::Struct(st) = value {
        if adytum_core::is_categorical_struct(st) {
            if let Some(slot) = st.slot_of("Values") {
                if let Some(Value::Cell(cell)) = st.data().get(slot) {
                    return cell.dims().clone();
                }
            }
        }
        if adytum_core::is_timetable_struct(st) {
            let rows = st
                .slot_of("Time")
                .and_then(|i| st.data().get(i))
                .map(|v| v.numel())
                .unwrap_or(0);
            let named = st
                .fields()
                .iter()
                .filter(|f| f.as_str() != "Time" && f.as_str() != "Data")
                .count();
            let cols = if named > 0 {
                named
            } else {
                st.slot_of("Data")
                    .and_then(|i| st.data().get(i))
                    .map(|v| v.dims().cols().max(1))
                    .unwrap_or(0)
            };
            return Dims::matrix(rows, cols);
        }
    }
    value.dims()
}

/// Dispatches a builtin call.
///
/// `nout` is the number of requested outputs; most builtins return one value.
pub fn call(name: &str, args: &[Value], nout: usize) -> Result<BuiltinResult, AdytumError> {
    let single = |value: Value| {
        Ok(BuiltinResult {
            values: vec![value],
            text: String::new(),
        })
    };
    match name {
        "realmax" => single(Value::scalar(f64::MAX)),
        "realmin" => single(Value::scalar(f64::MIN_POSITIVE)),
        "intmax" => single(int_extrema_value(args, true)),
        "intmin" => single(int_extrema_value(args, false)),
        "sscanf" => {
            let text = match args.first() {
                Some(Value::Char(a)) => a.as_string(),
                Some(Value::String(a)) => a.data().first().cloned().unwrap_or_default(),
                _ => String::new(),
            };
            let fmt = match args.get(1) {
                Some(Value::Char(a)) => a.as_string(),
                Some(Value::String(a)) => a.data().first().cloned().unwrap_or_default(),
                _ => "%f".to_string(),
            };
            let vals = crate::strings::scanf_bytes(&text, &fmt, None);
            let numeric = !vals.is_empty() && vals.iter().all(|v| v.as_f64().is_some());
            let data = if numeric {
                let nums: Vec<f64> = vals.iter().filter_map(|v| v.as_f64()).collect();
                Value::Double(NumericArray::from_column_major(
                    Dims::matrix(nums.len(), 1),
                    nums,
                ))
            } else if vals.len() == 1 {
                vals[0].clone()
            } else if vals.is_empty() {
                Value::Double(NumericArray::from_column_major(
                    Dims::matrix(0, 0),
                    Vec::new(),
                ))
            } else {
                let joined: String = vals
                    .iter()
                    .map(|v| match v {
                        Value::Char(a) => a.as_string(),
                        _ => String::new(),
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                Value::Char(CharArray::row(&joined))
            };
            let count = vals.len() as f64;
            let mut outputs = vec![
                data,
                Value::scalar(count),
                Value::Char(CharArray::row("")),
                Value::scalar(text.chars().count() as f64),
            ];
            outputs.truncate(nout.max(1));
            Ok(BuiltinResult {
                values: outputs,
                text: String::new(),
            })
        }
        "table2array" => single(extra::table2array(args)?),
        "array2table" => single(extra::array2table(args)?),
        "dir" => single(extra::dir_fn(args)?),
        "mkdir" => single(extra::mkdir_fn(args)?),
        "rmdir" => single(extra::rmdir_fn(args)?),
        "delete" => single(extra::delete_fn(args)?),
        "copyfile" => single(extra::copyfile_fn(args)?),
        "movefile" => single(extra::movefile_fn(args)?),
        "isfile" => single(extra::isfile_fn(args)?),
        "isfolder" => single(extra::isfolder_fn(args)?),
        "isabsolute" => single(extra::isabsolute_fn(args)?),
        "clc" => single(extra::clc_fn(args)?),
        "pause" => single(extra::pause_fn(args)?),
        "beep" => single(extra::beep_fn(args)?),
        "table" => {
            let table = table_ctor(args)?;
            single(Value::Table(table))
        }
        name if crate::strings::dispatch(name, args).is_some() => {
            crate::strings::dispatch(name, args).unwrap()
        }
        "video_reader_probe" | "video_reader_frame" => single(crate::video::dispatch(name, args)?),
        "zeros" | "ones" => {
            let (shape_args, class) = parse_class_arg(args);
            let dims = dims_from_shape(shape_args, 0)?;
            single(typed_array(
                dims,
                class.as_deref(),
                if name == "zeros" { 0.0 } else { 1.0 },
                false,
            ))
        }
        "eye" => single(eye_array(args)?),
        "linspace" => single(linspace(args)?),
        "diag" => single(diag(args)?),
        "reshape" => single(reshape(args)?),
        "repmat" => single(repmat(args)?),
        "size" => {
            let dims = effective_dims(first_arg(args)?);
            if let Some(second) = args.get(1) {
                let k = int_arg(second, "size")?;
                let value = if k >= 1 {
                    dims.as_slice().get(k - 1).copied().unwrap_or(1)
                } else {
                    0
                };
                single(Value::scalar(value as f64))
            } else if nout <= 1 {
                // One output: MATLAB returns the size row vector.
                let mut out: Vec<f64> = dims.as_slice().iter().map(|&d| d as f64).collect();
                if out.is_empty() {
                    out = vec![1.0, 1.0];
                }
                let n = out.len();
                single(Value::Double(adytum_core::NumericArray::from_column_major(
                    Dims::matrix(1, n),
                    out,
                )))
            } else {
                // Multiple outputs: one scalar per dimension.
                let mut out: Vec<f64> = dims.as_slice().iter().map(|&d| d as f64).collect();
                let extra = nout.saturating_sub(out.len());
                out.extend(std::iter::repeat_n(1.0, extra));
                let values: Vec<Value> = out.into_iter().map(Value::scalar).collect();
                Ok(BuiltinResult {
                    values,
                    text: String::new(),
                })
            }
        }
        "numel" => single(Value::scalar(
            effective_dims(first_arg(args)?).numel() as f64
        )),
        "length" => {
            let d = effective_dims(first_arg(args)?);
            let n = if d.numel() == 0 {
                0
            } else {
                d.as_slice().iter().copied().max().unwrap_or(0)
            };
            single(Value::scalar(n as f64))
        }
        "ndims" => single(Value::scalar(
            effective_dims(first_arg(args)?).ndims() as f64
        )),
        "isempty" => single(Value::logical_scalar(
            effective_dims(first_arg(args)?).numel() == 0,
        )),
        "isscalar" => single(Value::logical_scalar(
            effective_dims(first_arg(args)?).is_scalar(),
        )),
        "isvector" => single(Value::logical_scalar(
            effective_dims(first_arg(args)?).is_vector(),
        )),
        "isrow" => {
            let d = effective_dims(first_arg(args)?);
            single(Value::logical_scalar(d.rows() == 1 && d.ndims() == 2))
        }
        "iscolumn" => {
            let d = effective_dims(first_arg(args)?);
            single(Value::logical_scalar(d.cols() == 1 && d.ndims() == 2))
        }
        "class" => {
            let value = first_arg(args)?;
            let name = if let Some(name) = graphics::handle_class_name(value) {
                name.to_string()
            } else {
                match value {
                    Value::ClassObject(o) => o.class.clone(),
                    Value::Struct(st) if adytum_core::is_duration_struct(st) => {
                        "duration".to_string()
                    }
                    Value::Struct(st) if adytum_core::is_calendar_duration_struct(st) => {
                        "calendarDuration".to_string()
                    }
                    Value::Struct(st) if adytum_core::is_datetime_struct(st) => {
                        "datetime".to_string()
                    }
                    Value::Struct(st) if adytum_core::is_categorical_struct(st) => {
                        "categorical".to_string()
                    }
                    Value::Struct(st) if adytum_core::is_timetable_struct(st) => {
                        "timetable".to_string()
                    }
                    other => other.class_name().to_string(),
                }
            };
            single(Value::Char(CharArray::row(&name)))
        }
        "isnumeric" => single(Value::logical_scalar(first_arg(args)?.is_numeric())),
        "isreal" => {
            let real = match first_arg(args)? {
                Value::Complex(a) => a.data().iter().all(|z| z.im == 0.0),
                Value::Double(_) | Value::Single(_) | Value::Int(_) | Value::Logical(_) => true,
                _ => false,
            };
            single(Value::logical_scalar(real))
        }
        "islogical" => single(Value::logical_scalar(matches!(
            first_arg(args)?,
            Value::Logical(_)
        ))),
        "ischar" => single(Value::logical_scalar(matches!(
            first_arg(args)?,
            Value::Char(_)
        ))),
        "iscell" => single(Value::logical_scalar(matches!(
            first_arg(args)?,
            Value::Cell(_)
        ))),
        "isstruct" => single(Value::logical_scalar(matches!(
            first_arg(args)?,
            Value::Struct(_)
        ))),
        "isequal" => {
            if args.len() < 2 {
                return Err(rt_error(
                    "Adytum:InvalidCall",
                    "isequal needs at least two arguments",
                ));
            }
            let equal = args.windows(2).all(|w| isequal_pair(&w[0], &w[1]));
            single(Value::logical_scalar(equal))
        }
        "isnan" | "isinf" | "isfinite" => single(elementwise_predicate(name, first_arg(args)?)),
        "abs" | "sqrt" | "exp" | "log" | "log2" | "log10" | "floor" | "ceil" | "round" | "fix"
        | "sign" | "real" | "imag" | "conj" | "angle" | "sin" | "cos" | "tan" => {
            if args.len() > 1 {
                return Err(rt_error(
                    "Adytum:TooManyInputs",
                    format!("function '{name}' called with too many inputs"),
                ));
            }
            if nout > 1 {
                return Err(rt_error(
                    "Adytum:TooManyOutputs",
                    format!("function '{name}' called with too many outputs"),
                ));
            }
            single(elementwise_math(name, first_arg(args)?)?)
        }
        "complex" => {
            let re = args
                .first()
                .ok_or_else(|| rt_error("Adytum:InvalidCall", "complex needs arguments"))?;
            let im = args.get(1);
            single(complex_build(re, im)?)
        }
        "mod" | "rem" => single(pairwise(name, args)?),
        "sum" | "prod" => single(reduction(name, args)?),
        "cumsum" => single(cumsum(args)?),
        "mean" => single(mean(args)?),
        "min" | "max" => {
            let (val, idx) = minmax(name, args)?;
            if nout >= 2 {
                Ok(BuiltinResult {
                    values: vec![val, idx],
                    text: String::new(),
                })
            } else {
                single(val)
            }
        }
        "find" => {
            if nout >= 2 {
                let vals = find_multi(args, nout)?;
                Ok(BuiltinResult {
                    values: vals,
                    text: String::new(),
                })
            } else {
                single(find(args)?)
            }
        }
        "deal" => {
            let values = if args.len() == 1 {
                vec![args[0].clone(); nout.max(1)]
            } else {
                args.to_vec()
            };
            Ok(BuiltinResult {
                values,
                text: String::new(),
            })
        }
        "disp" => {
            let value = first_arg(args)?;
            let text = match value {
                Value::Char(a) => {
                    let dims = a.dims();
                    let rows = dims.rows();
                    let cols = dims.cols();
                    if rows <= 1 {
                        a.as_string()
                    } else {
                        let units = a.data();
                        let mut lines = Vec::with_capacity(rows);
                        for r in 0..rows {
                            let row: Vec<u16> = (0..cols).map(|c| units[r + c * rows]).collect();
                            lines.push(String::from_utf16_lossy(&row));
                        }
                        lines.join("\n")
                    }
                }
                Value::String(a) if a.numel() == 1 => a.data().first().cloned().unwrap_or_default(),
                _ => display::format_value(value, display::Format::Short),
            };
            Ok(BuiltinResult {
                values: vec![Value::empty_double()],
                text: format!("{text}\n"),
            })
        }
        "fprintf" | "sprintf" => {
            let fmt = string_arg(first_arg(args)?, name)?;
            let rest: Vec<Value> = args.iter().skip(1).cloned().collect();
            let text = format_printf(&fmt, &rest)?;
            if name == "fprintf" {
                Ok(BuiltinResult {
                    values: vec![Value::scalar(text.chars().count() as f64)],
                    text,
                })
            } else {
                single(Value::Char(CharArray::row(&text)))
            }
        }
        "num2str" | "int2str" => {
            let value = first_arg(args)?;
            if name == "int2str" {
                single(int2str(value))
            } else if let Some(prec) = args.get(1).and_then(Value::as_f64) {
                single(num2str_precision(value, prec.max(0.0) as usize))
            } else if let Some(fmt) = args.get(1).and_then(|v| match v {
                Value::Char(a) => Some(a.as_string()),
                Value::String(sv) => sv.data().first().cloned(),
                _ => None,
            }) {
                let text = format_printf(&fmt, std::slice::from_ref(value))?;
                single(Value::Char(CharArray::row(&text)))
            } else {
                single(num2str(value, name))
            }
        }
        "typecast" => single(extra::typecast_fn(args)?),
        "swapbytes" => single(extra::swapbytes_fn(args)?),
        "double" | "single" => single(cast_float(first_arg(args)?, name)),
        "logical" => single(cast_logical(first_arg(args)?)),
        "char" => single(cast_char(first_arg(args)?)),
        "int8" | "int16" | "int32" | "int64" | "uint8" | "uint16" | "uint32" | "uint64" => {
            let kind = IntKind::from_class(name).unwrap();
            single(cast_int(first_arg(args)?, kind))
        }
        "error" => {
            let (id, message) = error_args(args)?;
            Err(rt_error(&id, message))
        }
        "pi" => single(Value::scalar(std::f64::consts::PI)),
        "true" => {
            if args.is_empty() {
                single(Value::logical_scalar(true))
            } else {
                single(scalar_array(args, |n| {
                    let len = n.numel();
                    Value::Logical(LogicalArray::from_column_major(n, vec![true; len]))
                })?)
            }
        }
        "false" => {
            if args.is_empty() {
                single(Value::logical_scalar(false))
            } else {
                single(scalar_array(args, |n| {
                    let len = n.numel();
                    Value::Logical(LogicalArray::from_column_major(n, vec![false; len]))
                })?)
            }
        }
        "Inf" | "inf" | "NaN" | "nan" => {
            let base = match name {
                "Inf" | "inf" => f64::INFINITY,
                _ => f64::NAN,
            };
            if args.is_empty() {
                single(Value::scalar(base))
            } else {
                single(scalar_array(args, move |n| {
                    Value::Double(NumericArray::filled(n, base))
                })?)
            }
        }
        "eps" => {
            if args.is_empty() {
                return single(Value::scalar(f64::EPSILON));
            }
            let arg = first_arg(args)?;
            if let Value::Single(a) = arg {
                let data: Vec<f32> = a
                    .data()
                    .iter()
                    .map(|&x| {
                        let xf = x as f64;
                        if xf == 0.0 {
                            f32::from_bits(1)
                        } else if !xf.is_finite() {
                            f32::NAN
                        } else {
                            let e = xf.abs().log2().floor() as i32 - 23;
                            (2.0f64).powi(e) as f32
                        }
                    })
                    .collect();
                return single(Value::Single(adytum_core::SingleArray::from_column_major(
                    a.dims().clone(),
                    data,
                )));
            }
            let (dims, data) = match arg {
                Value::Double(a) => (a.dims().clone(), a.data().to_vec()),
                Value::Complex(a) => (a.dims().clone(), a.data().iter().map(|z| z.re).collect()),
                Value::Int(a) => (
                    a.dims().clone(),
                    a.data().iter().map(|&x| x as f64).collect(),
                ),
                Value::Logical(a) => (
                    a.dims().clone(),
                    a.data()
                        .iter()
                        .map(|&b| if b { 1.0 } else { 0.0 })
                        .collect(),
                ),
                Value::Char(a) => (
                    a.dims().clone(),
                    a.data().iter().map(|&u| u as f64).collect(),
                ),
                _ => return single(Value::scalar(f64::EPSILON)),
            };
            let out: Vec<f64> = data
                .iter()
                .map(|&x| {
                    if x == 0.0 {
                        f64::from_bits(1)
                    } else if !x.is_finite() {
                        f64::NAN
                    } else {
                        let e = x.abs().log2().floor() as i32 - 52;
                        (2.0f64).powi(e)
                    }
                })
                .collect();
            single(Value::Double(NumericArray::from_column_major(dims, out)))
        }
        "nargin" => Err(rt_error(
            "Adytum:Unsupported",
            "nargin is implemented by the VM frame",
        )),
        "nargout" => Err(rt_error(
            "Adytum:Unsupported",
            "nargout is implemented by the VM frame",
        )),
        "isobject" => single(Value::logical_scalar(matches!(
            first_arg(args)?,
            Value::ClassObject(_)
        ))),
        "ishandle" => single(Value::logical_scalar(
            matches!(first_arg(args)?, Value::Handle(_))
                || graphics::is_figure_handle(first_arg(args)?)
                || graphics::is_graphics_value(first_arg(args)?),
        )),
        "isgraphics" => single(Value::logical_scalar(
            graphics::is_figure_handle(first_arg(args)?)
                || graphics::is_graphics_value(first_arg(args)?),
        )),
        "any" => single(extra::any(args)?),
        "all" => single(extra::all(args)?),
        "nnz" => single(extra::nnz(args)?),
        "sort" => {
            let sorted = extra::sort(args)?;
            if nout >= 2 {
                let idx = extra::sort_indices(args)?;
                Ok(crate::BuiltinResult {
                    values: vec![sorted, idx],
                    text: String::new(),
                })
            } else {
                single(sorted)
            }
        }
        "sortrows" => single(extra::sortrows(args)?),
        "unique" => {
            if nout >= 2 {
                let vals = extra::unique_outputs(args)?;
                let mut out = vals;
                out.truncate(nout);
                Ok(BuiltinResult {
                    values: out,
                    text: String::new(),
                })
            } else {
                single(extra::unique(args)?)
            }
        }
        "ismember" => {
            if nout >= 2 {
                let mut vals = extra::ismember_outputs(args)?;
                vals.truncate(nout);
                Ok(BuiltinResult {
                    values: vals,
                    text: String::new(),
                })
            } else {
                single(extra::ismember(args)?)
            }
        }
        "setdiff" => single(extra::setdiff(args)?),
        "union" => single(extra::union(args)?),
        "intersect" => {
            if nout >= 2 && extra::rows_flag(args) {
                let vals = extra::intersect_outputs(args)?;
                let mut out = vals;
                out.truncate(nout);
                return Ok(crate::BuiltinResult {
                    values: out,
                    text: String::new(),
                });
            }
            single(extra::intersect(args)?)
        }
        "factorial" => single(extra::factorial(args)?),
        "erf" => single(extra::erf_fn(args)?),
        "erfc" => single(extra::erfc_fn(args)?),
        "gammaln" => single(extra::gammaln_fn(args)?),
        "nthroot" => single(extra::nthroot_fn(args)?),
        "idivide" => single(extra::idivide_fn(args)?),
        "factor" => single(extra::factor_fn(args)?),
        "nchoosek" => single(extra::nchoosek(args)?),
        "primes" => single(extra::primes(args)?),
        "isprime" => single(extra::isprime(args)?),
        "gcd" => single(extra::gcd(args)?),
        "lcm" => single(extra::lcm(args)?),
        "hypot" => single(extra::hypot(args)?),
        "atan2" => single(extra::atan2(args)?),
        "power" => single(extra::power(args)?),
        "asin" | "acos" => single(elementwise_math(name, first_arg(args)?)?),
        "atan" | "sinh" | "cosh" | "tanh" => single(extra::real_math(name, args)?),
        "cat" => single(extra::cat(args)?),
        "horzcat" => single(extra::horzcat_fn(args)?),
        "vertcat" => single(extra::vertcat_fn(args)?),
        "flip" => single(extra::flip(args)?),
        "fliplr" => single(extra::fliplr(args)?),
        "flipud" => single(extra::flipud(args)?),
        "rot90" => single(extra::rot90(args)?),
        "circshift" => single(extra::circshift(args)?),
        "permute" => single(extra::permute(args)?),
        "ipermute" => single(extra::ipermute(args)?),
        "squeeze" => single(extra::squeeze(args)?),
        "tril" => single(extra::tril(args)?),
        "triu" => single(extra::triu(args)?),
        "logspace" => single(extra::logspace_fn(args)?),
        "meshgrid" => Ok(BuiltinResult {
            values: extra::meshgrid(args, nout)?,
            text: String::new(),
        }),
        "ndgrid" => Ok(BuiltinResult {
            values: extra::ndgrid(args, nout)?,
            text: String::new(),
        }),
        "strcmp" => single(extra::strcmp_fn(args, false)?),
        "strcmpi" => single(extra::strcmp_fn(args, true)?),
        "strncmp" => single(extra::strncmp_fn(args, false)?),
        "strncmpi" => single(extra::strncmp_fn(args, true)?),
        "strcat" => single(extra::strcat_fn(args)?),
        "strrep" => single(extra::strrep(args)?),
        "strfind" => single(extra::strfind(args)?),
        "strsplit" => extra::strsplit(args),
        "jsonencode" => single(json::jsonencode(args)?),
        "jsondecode" => single(json::jsondecode(args)?),
        "webread" => single(web::webread(args)?),
        "websave" => single(web::websave(args)?),
        "urlread" => Ok(BuiltinResult {
            values: web::urlread(args)?,
            text: String::new(),
        }),
        "urlwrite" => Ok(BuiltinResult {
            values: web::urlwrite(args)?,
            text: String::new(),
        }),
        "xmlread" => single(xml::xmlread(args)?),
        "xmlwrite" => single(xml::xmlwrite(args)?),
        "xlsxwrite" => single(xlsx::xlsx_write_builtin(args)?),
        "xlsxread" => single(xlsx::xlsx_read_builtin(args)?),
        "sheetnames" => single(xlsx::sheetnames_builtin(args)?),
        "figure" => single(graphics::figure(args)?),
        "gcf" => single(graphics::gcf(args)?),
        "findobj" => single(graphics::findobj(args)?),
        "clf" => single(graphics::clf(args)?),
        "plot" => single(graphics::plot(args)?),
        "hold" => single(graphics::hold(args)?),
        "ishold" => single(graphics::ishold(args)?),
        "cla" => single(graphics::cla(args)?),
        "grid" => single(graphics::grid(args)?),
        "title" => single(graphics::title(args)?),
        "xlabel" => single(graphics::xlabel(args)?),
        "ylabel" => single(graphics::ylabel(args)?),
        "scatter" => single(graphics::scatter(args)?),
        "bar" => single(graphics::bar(args)?),
        "hist" => single(graphics::hist(args)?),
        "subplot" => single(graphics::subplot(args)?),
        "legend" => single(graphics::legend(args)?),
        "axis" => single(graphics::axis(args)?),
        "xlim" => single(graphics::xlim(args)?),
        "ylim" => single(graphics::ylim(args)?),
        "loglog" => single(graphics::loglog(args)?),
        "semilogx" => single(graphics::semilogx(args)?),
        "semilogy" => single(graphics::semilogy(args)?),
        "stem" => single(graphics::stem(args)?),
        "stairs" => single(graphics::stairs(args)?),
        "area" => single(graphics::area(args)?),
        "barh" => single(graphics::barh(args)?),
        "errorbar" => single(graphics::errorbar(args)?),
        "contour" => single(graphics::contour(args)?),
        "contourf" => single(graphics::contourf(args)?),
        "imagesc" => single(graphics::imagesc(args)?),
        "pcolor" => single(graphics::pcolor(args)?),
        "colormap" => single(graphics::colormap(args)?),
        "colorbar" => single(graphics::colorbar(args)?),
        "caxis" | "clim" => single(graphics::caxis(args)?),
        "text" => single(graphics::text(args)?),
        "line" => single(graphics::line(args)?),
        "rectangle" => single(graphics::rectangle(args)?),
        "annotation" => single(graphics::annotation(args)?),
        "set" => single(graphics::set_fn(args)?),
        "get" => single(graphics::get_fn(args)?),
        "gco" => single(graphics::gco(args)?),
        "zlim" => single(graphics::zlim(args)?),
        "tiledlayout" => single(graphics::tiledlayout(args)?),
        "nexttile" => single(graphics::nexttile(args)?),
        "heatmap" => single(graphics::heatmap(args)?),
        "fill" => single(graphics::fill(args)?),
        "patch" => single(graphics::patch(args)?),
        "quiver3" => single(graphics::quiver3(args)?),
        "peaks" => single(graphics::peaks(args)?),
        "sphere" => Ok(BuiltinResult {
            values: graphics::sphere(args, nout)?,
            text: String::new(),
        }),
        "cylinder" => Ok(BuiltinResult {
            values: graphics::cylinder(args, nout)?,
            text: String::new(),
        }),
        "plotmatrix" => single(graphics::plotmatrix(args)?),
        "shading" | "lighting" | "view" => single(graphics::noop_3d(args)?),
        "box" => single(graphics::box_fn(args)?),
        "zlabel" => single(graphics::zlabel(args)?),
        "yyaxis" => single(graphics::yyaxis(args)?),
        "plot3" => single(graphics::plot3(args)?),
        "surf" => single(graphics::surf(args)?),
        "mesh" => single(graphics::mesh(args)?),
        "sgtitle" => single(graphics::sgtitle(args)?),
        "drawnow" => single(graphics::drawnow(args)?),
        "close" => single(graphics::close(args)?),
        "more" => single(extra::more_fn(args)?),
        "echo" => single(extra::echo_fn(args)?),
        "diary" => single(extra::diary_fn(args)?),
        "contour3" => single(graphics::contour3(args)?),
        "quiver" => single(graphics::quiver(args)?),
        "scatter3" => single(graphics::scatter3(args)?),
        "slice" => single(graphics::slice(args)?),
        "surf3" => single(graphics::surf3(args)?),
        "histogram" => single(graphics::histogram(args)?),
        "histogram2" => single(graphics::histogram2(args)?),
        "boxplot" => single(graphics::boxplot(args)?),
        "surfc" => single(graphics::surfc(args)?),
        "meshc" => single(graphics::meshc(args)?),
        "waterfall" => single(graphics::waterfall(args)?),
        "ribbon" => single(graphics::ribbon(args)?),
        "trisurf" => single(graphics::trisurf(args)?),
        "bar3" => single(graphics::bar3(args)?),
        "hist3" => single(graphics::hist3(args)?),
        "stem3" => single(graphics::stem3(args)?),
        "compass" => single(graphics::compass(args)?),
        "feather" => single(graphics::feather(args)?),
        "polarplot" => single(graphics::polarplot(args)?),
        "pie" => single(graphics::pie(args)?),
        "pie3" => single(graphics::pie3(args)?),
        "imread" => single(extra::imread(args)?),
        "imwrite" => single(extra::imwrite(args)?),
        "imshow" => single(extra::imshow(args)?),
        "loadlibrary" => single(extra::loadlibrary(args)?),
        "calllib" => single(extra::calllib(args)?),
        "libisloaded" => single(extra::libisloaded(args)?),
        "unloadlibrary" => single(extra::unloadlibrary(args)?),
        "gca" => single(graphics::gca(args)?),
        "saveas" | "print" | "exportgraphics" => single(graphics::saveas(args)?),
        "strjoin" => single(extra::strjoin(args)?),
        "strtrim" => single(extra::strtrim(args)?),
        "system" | "unix" => Ok(BuiltinResult {
            values: extra::system_fn(args, nout)?,
            text: String::new(),
        }),
        "audioread" => Ok(BuiltinResult {
            values: audio::audioread(args, nout)?,
            text: String::new(),
        }),
        "audiowrite" => single(audio::audiowrite(args)?),
        "getframe" => single(graphics::getframe(args)?),
        "strtok" => {
            let (token, remain) = extra::strtok_fn(args)?;
            Ok(BuiltinResult {
                values: vec![token, remain],
                text: String::new(),
            })
        }
        "strjust" => single(extra::strjust(args)?),
        "isvarname" => single(extra::isvarname(args)?),
        "gpuArray" => single(extra::gpu_array(args)?),
        "gather" => single(extra::gather(args)?),
        "isgpuarray" => single(extra::isgpuarray(args)?),
        "gpuDeviceCount" => single(extra::gpu_device_count(args)?),
        "gpuDevice" => single(extra::gpu_device(args)?),
        "maxNumCompThreads" => single(extra::max_num_comp_threads(args)?),
        "cummax" => single(extra::cummax(args)?),
        "cummin" => single(extra::cummin(args)?),
        "movmean" => single(extra::movmean(args)?),
        "movsum" => single(extra::movsum(args)?),
        "histc" => single(extra::histc(args)?),
        "issorted" => single(extra::issorted(args)?),
        "blkdiag" => single(extra::blkdiag(args)?),
        "groupsummary" => single(extra::groupsummary(args)?),
        "innerjoin" => single(extra::innerjoin(args)?),
        "outerjoin" => single(extra::outerjoin(args)?),
        "perms" => single(extra::perms(args)?),
        "blanks" => single(extra::blanks_fn(args)?),
        "deblank" => single(extra::deblank(args)?),
        "upper" => single(extra::upper(args)?),
        "lower" => single(extra::lower(args)?),
        "isspace" => single(extra::isspace_fn(args)?),
        "isletter" => single(extra::isletter(args)?),
        "isdigit" => single(extra::isdigit(args)?),
        "str2double" => single(extra::str2double(args)?),
        "mat2str" => single(extra::mat2str(args)?),
        "dec2bin" => single(extra::dec2bin(args)?),
        "bin2dec" => single(extra::bin2dec(args)?),
        "dec2hex" => single(extra::dec2hex(args)?),
        "hex2dec" => single(extra::hex2dec(args)?),
        "cell" => single(extra::cell_fn(args)?),
        "mat2cell" => single(extra::mat2cell_fn(args)?),
        "num2cell" => single(extra::num2cell(args)?),
        "cell2mat" => single(extra::cell2mat(args)?),
        "struct" => single(extra::struct_fn(args)?),
        "fieldnames" => single(extra::fieldnames(args)?),
        "isfield" => single(extra::isfield(args)?),
        "getfield" => single(extra::getfield(args)?),
        "setfield" => single(extra::setfield(args)?),
        "rmfield" => single(extra::rmfield(args)?),
        "orderfields" => single(extra::orderfields(args)?),
        "cell2struct" => single(extra::cell2struct(args)?),
        "struct2cell" => single(extra::struct2cell(args)?),
        "exist" => single(extra::exist_fn(args)?),
        "pwd" => single(extra::pwd_fn(args)?),
        "cd" => single(extra::cd_fn(args)?),
        "filesep" => single(extra::filesep(args)?),
        "fullfile" => single(extra::fullfile(args)?),
        "which" => single(extra::which_fn(args)?),
        "path" => single(extra::path_fn(args)?),
        "addpath" => single(extra::addpath(args)?),
        "rmpath" => single(extra::rmpath(args)?),
        "magic" => single(extra::magic(args)?),
        "tempname" => {
            use std::sync::atomic::{AtomicU64, Ordering};
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.subsec_nanos())
                .unwrap_or(0);
            let name = std::env::temp_dir()
                .join(format!("adytum_tmp_{}_{}_{}", std::process::id(), n, nanos))
                .display()
                .to_string();
            single(Value::Char(CharArray::row(&name)))
        }
        "istable" => single(Value::logical_scalar(matches!(
            first_arg(args)?,
            Value::Table(_)
        ))),
        "height" => single(Value::scalar(match first_arg(args)? {
            Value::Table(t) => t.nrows as f64,
            Value::Struct(st) if adytum_core::is_timetable_struct(st) => st
                .slot_of("Time")
                .and_then(|i| st.data().get(i))
                .map(|v| v.numel() as f64)
                .unwrap_or(0.0),
            v => v.dims().rows() as f64,
        })),
        "width" => single(Value::scalar(match first_arg(args)? {
            Value::Table(t) => t.names.len() as f64,
            Value::Struct(st) if adytum_core::is_timetable_struct(st) => {
                let named = st
                    .fields()
                    .iter()
                    .filter(|f| f.as_str() != "Time" && f.as_str() != "Data")
                    .count();
                if named > 0 {
                    named as f64
                } else {
                    st.slot_of("Data")
                        .and_then(|i| st.data().get(i))
                        .map(|v| match v {
                            Value::Double(a) => a.dims().cols().max(1) as f64,
                            Value::Single(a) => a.dims().cols().max(1) as f64,
                            Value::Int(a) => a.dims().cols().max(1) as f64,
                            _ => 1.0,
                        })
                        .unwrap_or(0.0)
                }
            }
            v => v.dims().cols() as f64,
        })),
        "sparse" => single(extra::sparse_fn(args)?),
        "speye" => single(extra::speye(args)?),
        "spdiags" => single(extra::spdiags(args)?),
        "full" => single(extra::full(args)?),
        "issparse" => single(extra::issparse(args)?),
        "nonzeros" => single(extra::nonzeros(args)?),
        "mustBePositive"
        | "mustBeNonnegative"
        | "mustBeInteger"
        | "mustBeMember"
        | "mustBeNumeric"
        | "mustBeFinite"
        | "mustBeReal"
        | "mustBeScalarOrEmpty" => single(extra::must_be(name, args)?),
        "validateattributes" => single(extra::validate_attributes(args)?),
        "mode" => single(extra::mode_fn(args)?),
        "toeplitz" => single(extra::toeplitz(args)?),
        "nextpow2" => single(extra::nextpow2(args)?),
        "bitand" | "bitor" | "bitxor" | "bitshift" | "bitcmp" => single(extra::bit_op(name, args)?),
        "strvcat" => single(extra::strvcat(args)?),
        "strings" => single(extra::strings_fn(args)?),
        "i" | "j" => single(Value::complex_scalar(Complex::I)),
        "xor" | "and" | "or" | "not" => single(extra::logic_fn(name, args)?),
        "ismatrix" => single(extra::ismatrix(args)?),
        "isequaln" => single(extra::isequaln(args)?),
        "str2func" => single(extra::str2func(args)?),
        "func2str" => single(extra::func2str(args)?),
        "cumprod" => single(extra::cumprod(args)?),
        "diff" => single(extra::diff(args)?),
        "median" => single(extra::median(args)?),
        "std" | "var" => single(extra::var_std(name, args)?),
        "inv" => single(adytum_linalg::inv(&dense_linalg_arg(first_arg(args)?)?)?),
        "det" => {
            let dense = dense_linalg_arg(first_arg(args)?)?;
            single(adytum_linalg::det(&dense)?)
        }
        "rank" => single(adytum_linalg::rank(&dense_linalg_arg(first_arg(args)?)?)?),
        "trace" => single(adytum_linalg::trace(&dense_linalg_arg(first_arg(args)?)?)?),
        "norm" => {
            let first = first_arg(args)?;
            if let Value::Sparse(sp) = first {
                let p_opt = args.get(1);
                let want_fro = match p_opt {
                    None => true,
                    Some(Value::Char(a)) => a.as_string().eq_ignore_ascii_case("fro"),
                    Some(Value::String(a)) => a
                        .data()
                        .first()
                        .is_some_and(|t| t.eq_ignore_ascii_case("fro")),
                    _ => false,
                };
                if want_fro {
                    let sum_sq: f64 = if sp.is_complex() {
                        sp.values()
                            .iter()
                            .zip(sp.imag().iter())
                            .map(|(re, im)| re * re + im * im)
                            .sum()
                    } else {
                        sp.values().iter().map(|v| v * v).sum()
                    };
                    single(Value::scalar(sum_sq.sqrt()))
                } else {
                    let mut a = args.to_vec();
                    a[0] = dense_linalg_arg(first)?;
                    single(adytum_linalg::norm(&a)?)
                }
            } else {
                single(adytum_linalg::norm(args)?)
            }
        }
        "cond" => {
            let mut a = args.to_vec();
            if !a.is_empty() {
                a[0] = dense_linalg_arg(&a[0])?;
            }
            single(adytum_linalg::cond(&a)?)
        }
        "pinv" => single(adytum_linalg::pinv(&dense_linalg_arg(first_arg(args)?)?)?),
        "null" => single(adytum_linalg::null_space(&dense_linalg_arg(first_arg(
            args,
        )?)?)?),
        "orth" => single(adytum_linalg::orth(&dense_linalg_arg(first_arg(args)?)?)?),
        "kron" => single(adytum_linalg::kron(
            first_arg(args)?,
            args.get(1)
                .ok_or_else(|| rt_error("Adytum:InvalidCall", "kron needs two arguments"))?,
        )?),
        "chol" => {
            let lower = args.get(1).is_some_and(|v| match v {
                Value::Char(a) => a.as_string().eq_ignore_ascii_case("lower"),
                Value::String(a) => a
                    .data()
                    .first()
                    .is_some_and(|t| t.eq_ignore_ascii_case("lower")),
                _ => false,
            });
            if nout >= 2 {
                Ok(BuiltinResult {
                    values: adytum_linalg::chol_with_p(first_arg(args)?, lower)?,
                    text: String::new(),
                })
            } else {
                single(adytum_linalg::chol_with(first_arg(args)?, lower)?)
            }
        }
        "lu" => {
            let vector = args.iter().skip(1).any(|opt| match opt {
                Value::Char(a) => a.as_string().eq_ignore_ascii_case("vector"),
                Value::String(a) => a
                    .data()
                    .first()
                    .is_some_and(|t| t.eq_ignore_ascii_case("vector")),
                _ => false,
            });
            let values = adytum_linalg::lu_with(first_arg(args)?, nout.max(1), vector)?;
            Ok(BuiltinResult {
                values,
                text: String::new(),
            })
        }
        "qr" => {
            let mut econ = false;
            let mut vector = false;
            for opt in args.iter().skip(1) {
                match opt {
                    Value::Double(a) if a.numel() == 1 => {
                        if a.data()[0] == 0.0 {
                            econ = true;
                        }
                    }
                    Value::Char(a) => {
                        let text = a.as_string();
                        if text.eq_ignore_ascii_case("econ") {
                            econ = true;
                        } else if text.eq_ignore_ascii_case("vector") {
                            vector = true;
                        }
                    }
                    Value::String(a) => {
                        let text = a.data().first().cloned().unwrap_or_default();
                        if text.eq_ignore_ascii_case("econ") {
                            econ = true;
                        } else if text.eq_ignore_ascii_case("vector") {
                            vector = true;
                        }
                    }
                    _ => {}
                }
            }
            let values = adytum_linalg::qr_with(first_arg(args)?, nout.max(1), econ, vector)?;
            Ok(BuiltinResult {
                values,
                text: String::new(),
            })
        }
        "fft" => single(fft::fft(args)?),
        "ifft" => single(fft::ifft(args)?),
        "fft2" => single(fft::fft2(args)?),
        "ifft2" => single(fft::ifft2(args)?),
        "fftn" => single(fft::fftn(args)?),
        "ifftn" => single(fft::ifftn(args)?),
        "isprop" => single(isprop_value(args)?),
        "charpoly" => single(adytum_linalg::charpoly(first_arg(args)?)?),
        "sqrtm" => single(adytum_linalg::sqrtm(first_arg(args)?)?),
        "eig" => {
            let values = if args.len() > 1 {
                adytum_linalg::eig_generalized(first_arg(args)?, &args[1], nout.max(1))?
            } else {
                adytum_linalg::eig(first_arg(args)?, nout.max(1))?
            };
            Ok(BuiltinResult {
                values,
                text: String::new(),
            })
        }
        "svd" => {
            let econ = match args.get(1) {
                Some(Value::Double(a)) if a.numel() == 1 => a.data()[0] == 0.0,
                Some(Value::Char(a)) => a.as_string().eq_ignore_ascii_case("econ"),
                Some(Value::String(a)) => a
                    .data()
                    .first()
                    .is_some_and(|t| t.eq_ignore_ascii_case("econ")),
                _ => false,
            };
            let values = adytum_linalg::svd_with(first_arg(args)?, nout.max(1), econ)?;
            Ok(BuiltinResult {
                values,
                text: String::new(),
            })
        }
        "hess" => {
            let values = adytum_linalg::hess(first_arg(args)?, nout.max(1))?;
            Ok(BuiltinResult {
                values,
                text: String::new(),
            })
        }
        "schur" => {
            let complex = args.iter().skip(1).any(|opt| match opt {
                Value::Char(a) => a.as_string().eq_ignore_ascii_case("complex"),
                Value::String(a) => a
                    .data()
                    .first()
                    .is_some_and(|t| t.eq_ignore_ascii_case("complex")),
                _ => false,
            });
            let values = adytum_linalg::schur_with(first_arg(args)?, nout.max(1), complex)?;
            Ok(BuiltinResult {
                values,
                text: String::new(),
            })
        }
        "qz" => {
            if args.len() < 2 || args.len() > 3 {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    "qz: expects 2 or 3 arguments (A, B [, mode])",
                ));
            }
            let mode_owned = match args.get(2) {
                None => None,
                Some(Value::Char(a)) => Some(a.as_string()),
                Some(Value::String(a)) => a.data().first().cloned(),
                Some(_) => {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        "qz: mode must be the string 'real' or 'complex'",
                    ))
                }
            };
            let values = adytum_linalg::qz_with(
                &args[0],
                &args[1],
                nout.max(1),
                mode_owned.as_deref(),
            )?;
            Ok(BuiltinResult {
                values,
                text: String::new(),
            })
        }
        "gsvd" => {
            if args.len() < 2 || args.len() > 3 {
                return Err(rt_error(
                    "Adytum:InvalidArgument",
                    "gsvd: expects 2 or 3 arguments (A, B [, option])",
                ));
            }
            let option_owned = match args.get(2) {
                None => None,
                Some(Value::Char(a)) => Some(a.as_string()),
                Some(Value::String(a)) => a.data().first().cloned(),
                Some(Value::Double(a)) if a.numel() == 1 && a.data()[0] == 0.0 => {
                    Some("0".to_string())
                }
                Some(Value::Single(a)) if a.numel() == 1 && a.data()[0] == 0.0 => {
                    Some("0".to_string())
                }
                Some(Value::Int(a)) if a.numel() == 1 && a.data()[0] == 0 => {
                    Some("0".to_string())
                }
                Some(_) => {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        "gsvd: option must be 'none', 'orth' or 0",
                    ))
                }
            };
            let values = adytum_linalg::gsvd_with(
                &args[0],
                &args[1],
                nout.max(1),
                option_owned.as_deref(),
            )?;
            Ok(BuiltinResult {
                values,
                text: String::new(),
            })
        }
        other => Err(rt_error(
            "Adytum:UndefinedFunction",
            format!("'{other}' is not available yet (see docs/builtins.md)"),
        )),
    }
}

use adytum_core::AdytumError;

fn int_extrema_value(args: &[Value], is_max: bool) -> Value {
    let cls = match args.first() {
        Some(Value::Char(c)) => c.as_string(),
        Some(Value::String(a)) => a.data().first().cloned().unwrap_or_default(),
        Some(Value::Int(a)) => a.kind().class_name().to_string(),
        _ => "int32".to_string(),
    };
    let Some(kind) = adytum_core::IntKind::from_class(&cls) else {
        return Value::scalar(if is_max { f64::MAX } else { f64::MIN });
    };
    let v = if is_max { kind.max() } else { kind.min() };
    Value::Int(IntArray::from_column_major_saturating(
        kind,
        Dims::scalar(),
        vec![v],
    ))
}

fn dense_linalg_arg(value: &Value) -> Result<Value, AdytumError> {
    match value {
        Value::Sparse(_) => extra::full(std::slice::from_ref(value)),
        _ => Ok(value.clone()),
    }
}

fn first_arg(args: &[Value]) -> Result<&Value, AdytumError> {
    args.first()
        .ok_or_else(|| rt_error("Adytum:InvalidCall", "not enough input arguments"))
}

fn int_arg(value: &Value, name: &str) -> Result<usize, AdytumError> {
    value
        .as_f64()
        .filter(|x| x.is_finite() && *x >= 0.0)
        .map(|x| x as usize)
        .ok_or_else(|| {
            rt_error(
                "Adytum:InvalidArgument",
                format!("{name}: expected a non-negative integer"),
            )
        })
}

fn string_arg(value: &Value, name: &str) -> Result<String, AdytumError> {
    match value {
        Value::Char(a) => Ok(a.as_string()),
        Value::String(a) if a.numel() == 1 => Ok(a.data().first().cloned().unwrap_or_default()),
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            format!("{name}: expected a char or string argument"),
        )),
    }
}

fn dims_from_shape(args: &[Value], start: usize) -> Result<Dims, AdytumError> {
    let rest = &args[start..];
    if rest.is_empty() {
        return Err(rt_error("Adytum:InvalidCall", "missing size arguments"));
    }
    if rest.len() == 1 {
        // zeros(n) → n x n; zeros([r c]) → r x c.
        let first = &rest[0];
        if first.dims().is_scalar() {
            if let Some(n) = first.as_f64() {
                let n = n.max(0.0) as usize;
                return Ok(Dims::matrix(n, n));
            }
        }
        if let Value::Double(a) = first {
            let dims: Vec<usize> = a.data().iter().map(|&x| x.max(0.0) as usize).collect();
            return Ok(Dims::new(dims));
        }
        return Err(rt_error("Adytum:InvalidArgument", "invalid size argument"));
    }
    let mut dims = Vec::with_capacity(rest.len());
    for arg in rest {
        let n = arg
            .as_f64()
            .filter(|x| x.is_finite() && *x >= 0.0)
            .ok_or_else(|| {
                rt_error(
                    "Adytum:InvalidArgument",
                    "size must be non-negative integers",
                )
            })?;
        dims.push(n as usize);
    }
    Ok(Dims::new(dims))
}

fn parse_class_arg(args: &[Value]) -> (&[Value], Option<String>) {
    if let Some(last) = args.last() {
        let name = match last {
            Value::Char(a) => Some(a.as_string()),
            Value::String(a) if a.numel() == 1 => a.data().first().cloned(),
            _ => None,
        };
        if let Some(n) = name {
            let l = n.to_ascii_lowercase();
            if l == "double"
                || l == "single"
                || l == "logical"
                || adytum_core::IntKind::from_class(&l).is_some()
            {
                return (&args[..args.len() - 1], Some(l));
            }
        }
    }
    (args, None)
}

fn typed_array(dims: Dims, class: Option<&str>, fill: f64, diag: bool) -> Value {
    let n = dims.numel();
    let mut data = vec![fill; n];
    if diag {
        let (r, c) = (dims.rows(), dims.cols());
        for i in 0..r.min(c) {
            data[i + i * r] = 1.0;
        }
    }
    match class {
        Some("single") => Value::Single(SingleArray::from_column_major(
            dims,
            data.iter().map(|&x| x as f32).collect(),
        )),
        Some("logical") => Value::Logical(LogicalArray::from_column_major(
            dims,
            data.iter().map(|&x| x != 0.0).collect(),
        )),
        Some(name) if adytum_core::IntKind::from_class(name).is_some() => {
            let kind = adytum_core::IntKind::from_class(name).unwrap();
            Value::Int(IntArray::from_column_major_saturating(
                kind,
                dims,
                data.iter().map(|&x| x as i64).collect(),
            ))
        }
        _ => Value::Double(NumericArray::from_column_major(dims, data)),
    }
}

fn eye_array(args: &[Value]) -> Result<Value, AdytumError> {
    let (shape_args, class) = parse_class_arg(args);
    let dims = dims_from_shape(shape_args, 0)?;
    Ok(typed_array(dims, class.as_deref(), 0.0, true))
}

fn scalar_array(args: &[Value], build: impl Fn(Dims) -> Value) -> Result<Value, AdytumError> {
    let dims = dims_from_shape(args, 0)?;
    Ok(build(dims))
}

fn linspace(args: &[Value]) -> Result<Value, AdytumError> {
    let a = args
        .first()
        .and_then(Value::as_f64)
        .ok_or_else(|| rt_error("Adytum:InvalidCall", "linspace: missing a"))?;
    let b = args
        .get(1)
        .and_then(Value::as_f64)
        .ok_or_else(|| rt_error("Adytum:InvalidCall", "linspace: missing b"))?;
    let n = match args.get(2) {
        Some(v) => int_arg(v, "linspace")?,
        None => 100,
    };
    if n == 0 {
        return Ok(Value::Double(NumericArray::zeros(Dims::matrix(1, 0))));
    }
    if n == 1 {
        return Ok(Value::scalar(b));
    }
    let step = (b - a) / (n as f64 - 1.0);
    let mut data: Vec<f64> = (0..n).map(|i| a + step * i as f64).collect();
    data[n - 1] = b;
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::matrix(1, n),
        data,
    )))
}

fn diag(args: &[Value]) -> Result<Value, AdytumError> {
    let value = first_arg(args)?;
    let (dims, data) = complex_parts(value)
        .ok_or_else(|| rt_error("Adytum:InvalidArgument", "diag: expected a numeric array"))?;
    let k = args
        .get(1)
        .and_then(|v| v.as_f64())
        .map(|x| x.round() as i64)
        .unwrap_or(0);
    let abs_k = k.unsigned_abs() as usize;
    let zero = Complex::new(0.0, 0.0);
    if dims.ndims() == 2 && (dims.rows() == 1 || dims.cols() == 1) {
        let n = dims.numel();
        if n == 0 {
            return Ok(from_complex(Dims::matrix(0, 0), Vec::new()));
        }
        let size = n + abs_k;
        let mut out = vec![zero; size * size];
        for (i, &v) in data.iter().enumerate() {
            let row = i + if k < 0 { abs_k } else { 0 };
            let col = i + if k > 0 { abs_k } else { 0 };
            out[row + col * size] = v;
        }
        Ok(from_complex(Dims::matrix(size, size), out))
    } else {
        let (rows, cols) = (dims.rows(), dims.cols());
        let row0 = if k < 0 { abs_k } else { 0 };
        let col0 = if k > 0 { abs_k } else { 0 };
        if rows <= row0 || cols <= col0 {
            return Ok(from_complex(Dims::matrix(0, 1), Vec::new()));
        }
        let n = (rows - row0).min(cols - col0);
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            out.push(data[(i + row0) + (i + col0) * rows]);
        }
        Ok(from_complex(Dims::matrix(n, 1), out))
    }
}
fn real_vec(value: &Value) -> Result<(Dims, Vec<f64>), AdytumError> {
    match value {
        Value::Double(a) => Ok((a.dims().clone(), a.data().to_vec())),
        Value::Single(a) => Ok((
            a.dims().clone(),
            a.data().iter().map(|&v| v as f64).collect(),
        )),
        Value::Int(a) => Ok((
            a.dims().clone(),
            a.data().iter().map(|&v| v as f64).collect(),
        )),
        Value::Logical(a) => Ok((
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&v| if v { 1.0 } else { 0.0 })
                .collect(),
        )),
        Value::Char(a) => Ok((
            a.dims().clone(),
            a.data().iter().map(|&v| v as f64).collect(),
        )),
        _ => Err(rt_error(
            "Adytum:InvalidArgument",
            "expected a real numeric array",
        )),
    }
}

/// Converts a numeric value to complex data; the flag reports Complex input.
fn isprop_value(args: &[Value]) -> Result<Value, AdytumError> {
    let value = first_arg(args)?;
    let prop = match args.get(1) {
        Some(Value::Char(c)) => c.as_string(),
        Some(Value::String(a)) => a.data().first().cloned().unwrap_or_default(),
        _ => String::new(),
    };
    let found = match value {
        Value::ClassObject(obj) => obj.entries().iter().any(|(k, _)| *k == prop),
        Value::Struct(st) => st.slot_of(&prop).is_some(),
        _ => false,
    };
    Ok(Value::logical_scalar(found))
}

fn numeric_vec(value: &Value) -> Result<(Dims, Vec<Complex>, bool), AdytumError> {
    match value {
        Value::Complex(a) => Ok((a.dims().clone(), a.data().to_vec(), true)),
        other => {
            let (dims, data) = real_vec(other)?;
            Ok((
                dims,
                data.into_iter().map(|x| Complex::new(x, 0.0)).collect(),
                false,
            ))
        }
    }
}

fn reduce_along_complex(
    dims: &Dims,
    data: &[Complex],
    dim: usize,
    init: Complex,
    f: impl Fn(Complex, Complex) -> Complex,
) -> (Dims, Vec<Complex>) {
    let mut shape: Vec<usize> = dims.as_slice().to_vec();
    let nd = shape.len().max(dim).max(2);
    shape.resize(nd, 1);
    let d = dim - 1;
    let stride: usize = shape[..d].iter().product::<usize>();
    let len = shape[d];
    let outer: usize = shape[d + 1..].iter().product::<usize>();
    let mut out_dims = shape.clone();
    out_dims[d] = 1;
    let mut out = Vec::with_capacity(stride * outer);
    for o in 0..outer {
        for s in 0..stride {
            let mut acc = init;
            for k in 0..len {
                acc = f(acc, data[o * stride * len + k * stride + s]);
            }
            out.push(acc);
        }
    }
    (Dims::new(out_dims), out)
}

fn complex_array(dims: Dims, data: Vec<Complex>) -> Value {
    Value::Complex(ComplexArray::from_column_major(dims, data))
}

/// Complex ordering key: (magnitude, argument).
fn ckey(z: Complex) -> (f64, f64) {
    (z.abs(), z.arg())
}

/// True when `a` should replace `b` for min/max under (|z|, arg z) ordering.
fn cbest(a: Complex, b: Complex, is_min: bool) -> bool {
    let (ka, kb) = (ckey(a), ckey(b));
    let ord = ka.partial_cmp(&kb).unwrap_or(std::cmp::Ordering::Equal);
    if is_min {
        ord == std::cmp::Ordering::Less
    } else {
        ord == std::cmp::Ordering::Greater
    }
}

fn reduction_complex(name: &str, args: &[Value], value: &Value) -> Result<Value, AdytumError> {
    let Value::Complex(a) = value else {
        unreachable!()
    };
    let dims = a.dims().clone();
    let data = a.data().to_vec();
    let opts = parse_reduce_opts(args, 1)?;
    let is_sum = name == "sum";
    let identity = Complex::new(if is_sum { 0.0 } else { 1.0 }, 0.0);
    if dims.numel() == 0 && dims.as_slice().iter().all(|&d| d == 0) {
        return Ok(Value::complex_scalar(identity));
    }
    if opts.all {
        let acc = data
            .iter()
            .filter(|z| !(opts.omitnan && isnan_c(**z)))
            .fold(identity, |acc, &x| if is_sum { acc + x } else { acc * x });
        return Ok(Value::complex_scalar(acc));
    }
    let dim = opts.dim.unwrap_or_else(|| first_non_singleton(&dims));
    let (out_dims, out) = reduce_along_complex(&dims, &data, dim, identity, |a, b| {
        if opts.omitnan && isnan_c(b) {
            a
        } else if is_sum {
            a + b
        } else {
            a * b
        }
    });
    Ok(complex_array(out_dims, out))
}

fn cumsum_complex(args: &[Value], value: &Value) -> Result<Value, AdytumError> {
    let Value::Complex(a) = value else {
        unreachable!()
    };
    let dims = a.dims().clone();
    let data = a.data().to_vec();
    let dim = args
        .get(1)
        .and_then(Value::as_f64)
        .map(|d| d.max(1.0) as usize)
        .unwrap_or_else(|| first_non_singleton(&dims));
    let mut shape: Vec<usize> = dims.as_slice().to_vec();
    let nd = shape.len().max(dim).max(2);
    shape.resize(nd, 1);
    let d = dim - 1;
    let stride: usize = shape[..d].iter().product::<usize>();
    let len = shape[d];
    let outer: usize = shape[d + 1..].iter().product::<usize>();
    let mut out = vec![Complex::default(); data.len()];
    for o in 0..outer {
        for s in 0..stride {
            let mut acc = Complex::default();
            for k in 0..len {
                let idx = o * stride * len + k * stride + s;
                acc = acc + data[idx];
                out[idx] = acc;
            }
        }
    }
    Ok(complex_array(Dims::new(shape), out))
}

fn mean_complex(args: &[Value], value: &Value) -> Result<Value, AdytumError> {
    let Value::Complex(a) = value else {
        unreachable!()
    };
    let dims = a.dims().clone();
    let data = a.data().to_vec();
    let opts = parse_reduce_opts(args, 1)?;
    if data.is_empty() {
        return Ok(Value::complex_scalar(Complex::new(f64::NAN, 0.0)));
    }
    if opts.all {
        let mut sum = Complex::default();
        let mut cnt = 0.0f64;
        for &z in &data {
            if opts.omitnan && isnan_c(z) {
                continue;
            }
            sum = sum + z;
            cnt += 1.0;
        }
        return Ok(Value::complex_scalar(if cnt == 0.0 {
            Complex::new(f64::NAN, 0.0)
        } else {
            sum.scale(1.0 / cnt)
        }));
    }
    let dim = opts.dim.unwrap_or_else(|| first_non_singleton(&dims));
    if !opts.omitnan {
        let count = dims.as_slice().get(dim - 1).copied().unwrap_or(1).max(1) as f64;
        let (out_dims, out) =
            reduce_along_complex(&dims, &data, dim, Complex::default(), |a, b| a + b);
        let scaled: Vec<Complex> = out.into_iter().map(|z| z.scale(1.0 / count)).collect();
        return Ok(complex_array(out_dims, scaled));
    }
    let (out_dims, sums) = reduce_along_complex(&dims, &data, dim, Complex::default(), |a, b| {
        if isnan_c(b) { a } else { a + b }
    });
    let (_, counts) = reduce_along_complex(&dims, &data, dim, Complex::default(), |a, b| {
        if isnan_c(b) {
            a
        } else {
            Complex::new(a.re + 1.0, a.im)
        }
    });
    let scaled: Vec<Complex> = sums
        .into_iter()
        .zip(counts)
        .map(|(s, c)| {
            if c.re == 0.0 {
                Complex::new(f64::NAN, 0.0)
            } else {
                s.scale(1.0 / c.re)
            }
        })
        .collect();
    Ok(complex_array(out_dims, scaled))
}

fn minmax_complex(name: &str, args: &[Value]) -> Result<(Value, Value), AdytumError> {
    let value = first_arg(args)?;
    let Value::Complex(a) = value else {
        unreachable!()
    };
    let dims = a.dims().clone();
    let data = a.data().to_vec();
    let is_min = name == "min";
    if let Some(second) = args.get(1) {
        let is_flag = matches!(second, Value::Char(_) | Value::String(_));
        let empty = matches!(second, Value::Double(x) if x.numel() == 0)
            || matches!(second, Value::Complex(x) if x.numel() == 0);
        if !empty && !is_flag {
            let (db, dbb, _) = numeric_vec(second)?;
            if !dbb.is_empty() {
                let n = data.len().max(dbb.len());
                let mut out = Vec::with_capacity(n);
                let mut idx = Vec::with_capacity(n);
                for i in 0..n {
                    let x = data[if data.len() == 1 { 0 } else { i % data.len() }];
                    let y = dbb[if dbb.len() == 1 { 0 } else { i % dbb.len() }];
                    let pick_x = !cbest(y, x, is_min);
                    out.push(if pick_x { x } else { y });
                    idx.push(if pick_x {
                        (i % data.len()) as f64 + 1.0
                    } else {
                        (i % dbb.len()) as f64 + 1.0
                    });
                }
                let out_dims = if data.len() >= dbb.len() { dims } else { db };
                return Ok((
                    complex_array(out_dims.clone(), out),
                    Value::Double(NumericArray::from_column_major(out_dims, idx)),
                ));
            }
        }
    }
    if dims.numel() == 0 {
        return Ok((Value::empty_double(), Value::empty_double()));
    }
    let opts = parse_reduce_opts(args, 1)?;
    let skip_nan = opts.nan_flag.unwrap_or(true);
    let pick = |vals: &[Complex]| -> (Complex, f64) {
        let mut best = Complex::default();
        let mut have = false;
        let mut bi = 1.0f64;
        let mut force_nan = false;
        let mut nan_idx = 1.0f64;
        for (i, &v) in vals.iter().enumerate() {
            if isnan_c(v) {
                if skip_nan {
                    continue;
                }
                if !force_nan {
                    force_nan = true;
                    nan_idx = (i + 1) as f64;
                }
                continue;
            }
            if !have || cbest(v, best, is_min) {
                best = v;
                bi = (i + 1) as f64;
                have = true;
            }
        }
        if force_nan {
            (Complex::new(f64::NAN, 0.0), nan_idx)
        } else if !have {
            (Complex::new(f64::NAN, 0.0), 1.0)
        } else {
            (best, bi)
        }
    };
    if opts.all {
        let (best, bi) = pick(&data);
        return Ok((Value::complex_scalar(best), Value::scalar(bi)));
    }
    let dim = opts.dim.unwrap_or_else(|| first_non_singleton(&dims));
    let mut shape: Vec<usize> = dims.as_slice().to_vec();
    let nd = shape.len().max(dim).max(2);
    shape.resize(nd, 1);
    let d = dim - 1;
    let len = shape[d];
    let stride: usize = shape[..d].iter().product::<usize>();
    let outer: usize = shape[d + 1..].iter().product::<usize>();
    let mut out_dims = shape.clone();
    out_dims[d] = 1;
    let mut vals = vec![Complex::default(); stride * outer];
    let mut idxs = vec![1.0; stride * outer];
    for o in 0..outer {
        for s in 0..stride {
            let oi = o * stride + s;
            let mut line = Vec::with_capacity(len);
            for kk in 0..len {
                line.push(data[o * stride * len + kk * stride + s]);
            }
            let (best, bi) = pick(&line);
            vals[oi] = best;
            idxs[oi] = bi;
        }
    }
    Ok((
        complex_array(Dims::new(out_dims.clone()), vals),
        Value::Double(NumericArray::from_column_major(Dims::new(out_dims), idxs)),
    ))
}

fn reshape(args: &[Value]) -> Result<Value, AdytumError> {
    let value = first_arg(args)?;
    let total = value.numel();
    // Collect requested dimensions; `[]` is an inferred-size placeholder.
    let mut requested: Vec<Option<usize>> = Vec::new();
    let mut legacy_scalar = false;
    if args.len() == 2 {
        match &args[1] {
            Value::Double(a) if a.numel() == 0 => requested.push(None),
            Value::Double(a) if a.numel() > 1 => {
                for &x in a.data() {
                    if !x.is_finite() || x < 0.0 {
                        return Err(rt_error(
                            "Adytum:InvalidArgument",
                            "reshape: size must be non-negative integers",
                        ));
                    }
                    requested.push(Some(x as usize));
                }
            }
            other => {
                let n = other
                    .as_f64()
                    .filter(|x| x.is_finite() && *x >= 1.0)
                    .map(|x| x as usize)
                    .ok_or_else(|| {
                        rt_error("Adytum:InvalidArgument", "reshape: invalid size argument")
                    })?;
                legacy_scalar = true;
                requested.push(Some(n));
            }
        }
    } else {
        for arg in args.iter().skip(1) {
            match arg {
                Value::Double(a) if a.numel() == 0 => requested.push(None),
                Value::Double(a) => {
                    for &x in a.data() {
                        if !x.is_finite() || x < 0.0 || x.fract() != 0.0 {
                            return Err(rt_error(
                                "Adytum:InvalidArgument",
                                "reshape: size must be non-negative integers",
                            ));
                        }
                        requested.push(Some(x as usize));
                    }
                }
                other => {
                    let x = other
                        .as_f64()
                        .filter(|x| *x >= 0.0 && x.fract() == 0.0)
                        .ok_or_else(|| {
                            rt_error(
                                "Adytum:InvalidArgument",
                                "reshape: size must be non-negative integers",
                            )
                        })?;
                    requested.push(Some(x as usize));
                }
            }
        }
    }
    if legacy_scalar {
        let n = requested[0].unwrap_or(1).max(1);
        if total % n != 0 {
            return Err(rt_error(
                "Adytum:ReshapeError",
                format!("reshaping {total} elements into {n} elements"),
            ));
        }
        requested = vec![Some(n), Some((total / n).max(1))];
    }
    let known: usize = requested.iter().filter_map(|x| *x).product();
    let placeholders = requested.iter().filter(|x| x.is_none()).count();
    let mut shape: Vec<usize> = Vec::with_capacity(requested.len());
    if placeholders > 1 {
        return Err(rt_error(
            "Adytum:ReshapeError",
            "reshape: only one dimension can be inferred",
        ));
    } else if placeholders == 1 {
        if known == 0 || total % known != 0 {
            return Err(rt_error(
                "Adytum:ReshapeError",
                format!("reshaping {total} elements into {known} elements"),
            ));
        }
        let inferred = total / known;
        for r in requested {
            shape.push(r.unwrap_or(inferred));
        }
    } else {
        for r in requested {
            shape.push(r.unwrap_or(1));
        }
    }
    let dims = Dims::new(shape);
    if dims.numel() != total {
        return Err(rt_error(
            "Adytum:ReshapeError",
            format!("reshaping {total} elements into {} elements", dims.numel()),
        ));
    }
    match value {
        Value::Double(a) => Ok(Value::Double(NumericArray::from_column_major(
            dims,
            a.data().to_vec(),
        ))),
        Value::Complex(a) => Ok(Value::Complex(ComplexArray::from_column_major(
            dims,
            a.data().to_vec(),
        ))),
        Value::Single(a) => Ok(Value::Single(SingleArray::from_column_major(
            dims,
            a.data().to_vec(),
        ))),
        Value::Int(a) => Ok(Value::Int(IntArray::from_column_major_saturating(
            a.kind(),
            dims,
            a.data().to_vec(),
        ))),
        Value::Logical(a) => Ok(Value::Logical(LogicalArray::from_column_major(
            dims,
            a.data().to_vec(),
        ))),
        Value::Char(a) => Ok(Value::Char(CharArray::from_column_major(
            dims,
            a.data().to_vec(),
        ))),
        Value::String(a) => Ok(Value::String(adytum_core::StringArray::from_column_major(
            dims,
            a.data().to_vec(),
        ))),
        Value::Cell(a) => Ok(Value::Cell(CellArray::from_column_major(
            dims,
            a.data().to_vec(),
        ))),
        Value::Struct(a) => {
            // Element reordering keeps the per-element field block.
            let nf = a.nfields();
            let data = a.data().to_vec();
            let numel = dims.numel();
            if numel % nf != 0 {
                return Err(rt_error(
                    "Adytum:ReshapeError",
                    "struct element count is incompatible with its fields",
                ));
            }
            let ne = data.len() / nf;
            let mut out = Vec::with_capacity(data.len());
            for e in 0..ne {
                for f in 0..nf {
                    out.push(data[e * nf + f].clone());
                }
            }
            Ok(Value::Struct(adytum_core::StructArray::from_column_major(
                dims,
                a.fields().to_vec(),
                out,
            )))
        }
        other => Err(rt_error(
            "Adytum:ReshapeError",
            format!("reshape is not supported for {}", other.class_name()),
        )),
    }
}

fn repmat(args: &[Value]) -> Result<Value, AdytumError> {
    let value = first_arg(args)?;
    let (tr, tc) = if args.len() == 2 {
        let n = int_arg(&args[1], "repmat")?;
        (n, n)
    } else if args.len() >= 3 {
        (int_arg(&args[1], "repmat")?, int_arg(&args[2], "repmat")?)
    } else {
        return Err(rt_error(
            "Adytum:InvalidCall",
            "repmat needs a repeat factor",
        ));
    };
    let src_dims = value.dims();
    let rows = src_dims.rows();
    let cols = src_dims.cols();
    let new_r = rows * tr;
    let new_c = cols * tc;
    let dst_dims = Dims::matrix(new_r, new_c);
    // Column-major source index for each output element.
    let mut src_idx = Vec::with_capacity(new_r * new_c);
    for c in 0..new_c {
        for r in 0..new_r {
            src_idx.push((r % rows.max(1)) + (c % cols.max(1)) * rows);
        }
    }
    if let Value::Struct(a) = value {
        let nf = a.nfields();
        let mut data = Vec::with_capacity(new_r * new_c * nf);
        for &si in &src_idx {
            for f in 0..nf {
                data.push(a.data()[si * nf + f].clone());
            }
        }
        return Ok(Value::Struct(StructArray::from_column_major(
            dst_dims,
            a.fields().to_vec(),
            data,
        )));
    }
    let remap = |src: &[Value]| -> Vec<Value> { src_idx.iter().map(|&i| src[i].clone()).collect() };
    match value {
        Value::Cell(c) => Ok(Value::Cell(CellArray::from_column_major(
            dst_dims,
            remap(c.data()),
        ))),
        Value::String(a) => Ok(Value::String(adytum_core::StringArray::from_column_major(
            dst_dims,
            src_idx.iter().map(|&i| a.data()[i].clone()).collect(),
        ))),
        Value::Char(a) => Ok(Value::Char(CharArray::from_column_major(
            dst_dims,
            src_idx.iter().map(|&i| a.data()[i]).collect(),
        ))),
        Value::Logical(a) => Ok(Value::Logical(LogicalArray::from_column_major(
            dst_dims,
            src_idx.iter().map(|&i| a.data()[i]).collect(),
        ))),
        Value::Int(a) => Ok(Value::Int(IntArray::from_column_major_saturating(
            a.kind(),
            dst_dims,
            src_idx.iter().map(|&i| a.data()[i]).collect(),
        ))),
        Value::Single(a) => Ok(Value::Single(SingleArray::from_column_major(
            dst_dims,
            src_idx.iter().map(|&i| a.data()[i]).collect(),
        ))),
        Value::Complex(a) => Ok(Value::Complex(ComplexArray::from_column_major(
            dst_dims,
            src_idx.iter().map(|&i| a.data()[i]).collect(),
        ))),
        _ => {
            let (_, data) = real_vec(value)?;
            Ok(Value::Double(NumericArray::from_column_major(
                dst_dims,
                src_idx.iter().map(|&i| data[i]).collect(),
            )))
        }
    }
}
fn complex_parts(value: &Value) -> Option<(Dims, Vec<Complex>)> {
    match value {
        Value::Double(a) => Some((
            a.dims().clone(),
            a.data().iter().map(|&r| Complex::new(r, 0.0)).collect(),
        )),
        Value::Complex(a) => Some((a.dims().clone(), a.data().to_vec())),
        Value::Single(a) => Some((
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&r| Complex::new(r as f64, 0.0))
                .collect(),
        )),
        Value::Int(a) => Some((
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&r| Complex::new(r as f64, 0.0))
                .collect(),
        )),
        Value::Logical(a) => Some((
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&b| Complex::new(if b { 1.0 } else { 0.0 }, 0.0))
                .collect(),
        )),
        Value::Char(a) => Some((
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&u| Complex::new(u as f64, 0.0))
                .collect(),
        )),
        _ => None,
    }
}

fn from_complex(dims: Dims, data: Vec<Complex>) -> Value {
    if data.iter().all(|z| z.im == 0.0) {
        Value::Double(NumericArray::from_column_major(
            dims,
            data.iter().map(|z| z.re).collect(),
        ))
    } else {
        Value::Complex(adytum_core::ComplexArray::from_column_major(dims, data))
    }
}

fn elementwise_math(name: &str, value: &Value) -> Result<Value, AdytumError> {
    if let Value::Int(a) = value {
        if matches!(name, "abs" | "sign" | "floor" | "ceil" | "round" | "fix") {
            let out: Vec<i64> = a
                .data()
                .iter()
                .map(|&x| match name {
                    "abs" => x.saturating_abs(),
                    "sign" => x.signum(),
                    _ => x,
                })
                .collect();
            return Ok(Value::Int(IntArray::from_column_major_saturating(
                a.kind(),
                a.dims().clone(),
                out,
            )));
        }
    }
    let (dims, data) = complex_parts(value).ok_or_else(|| {
        rt_error(
            "Adytum:InvalidArgument",
            format!("{name}: expected a numeric array"),
        )
    })?;
    let out: Vec<Complex> = data
        .into_iter()
        .map(|z| match name {
            "abs" => Complex::new(z.abs(), 0.0),
            "sqrt" => z.sqrt(),
            "exp" => z.exp(),
            "log" => {
                let m = z.abs();
                Complex::new(m.ln(), z.arg())
            }
            "log2" => Complex::new(z.abs().log2(), z.arg() / std::f64::consts::LN_2),
            "log10" => Complex::new(z.abs().log10(), z.arg() / std::f64::consts::LOG10_E.ln()),
            "floor" => Complex::new(z.re.floor(), z.im.floor()),
            "ceil" => Complex::new(z.re.ceil(), z.im.ceil()),
            "round" => Complex::new(z.re.round(), z.im.round()),
            "fix" => Complex::new(z.re.trunc(), z.im.trunc()),
            "sign" => {
                let m = z.abs();
                if m == 0.0 {
                    Complex::new(0.0, 0.0)
                } else if z.re.is_nan() || z.im.is_nan() {
                    Complex::new(f64::NAN, 0.0)
                } else if m.is_infinite() {
                    if z.im == 0.0 {
                        Complex::new(z.re.signum(), 0.0)
                    } else {
                        Complex::new(z.re / m, z.im / m)
                    }
                } else {
                    Complex::new(z.re / m, z.im / m)
                }
            }
            "real" => Complex::new(z.re, 0.0),
            "imag" => Complex::new(z.im, 0.0),
            "conj" => z.conj(),
            "angle" => Complex::new(z.arg(), 0.0),
            "sin" => complex_sin(z),
            "cos" => complex_cos(z),
            "tan" => complex_sin(z) / complex_cos(z),
            "asin" => complex_asin(z),
            "acos" => Complex::new(std::f64::consts::FRAC_PI_2, 0.0) - complex_asin(z),
            _ => z,
        })
        .collect();
    Ok(from_complex(dims, out))
}

fn complex_sin(z: Complex) -> Complex {
    // sin(a+bi) = sin a cosh b + i cos a sinh b
    let (a, b) = (z.re, z.im);
    Complex::new(a.sin() * b.cosh(), a.cos() * b.sinh())
}

fn complex_cos(z: Complex) -> Complex {
    // cos(a+bi) = cos a cosh b - i sin a sinh b
    let (a, b) = (z.re, z.im);
    Complex::new(a.cos() * b.cosh(), -a.sin() * b.sinh())
}

fn complex_log(z: Complex) -> Complex {
    Complex::new(z.abs().ln(), z.arg())
}

fn complex_asin(z: Complex) -> Complex {
    // Principal branch; real inputs outside [-1,1] use the standard
    // real-axis continuation matching MATLAB.
    if z.im == 0.0 && z.re.is_finite() {
        let x = z.re;
        if x > 1.0 {
            return Complex::new(std::f64::consts::FRAC_PI_2, x.acosh());
        }
        if x < -1.0 {
            return Complex::new(-std::f64::consts::FRAC_PI_2, (-x).acosh());
        }
        return Complex::new(x.asin(), 0.0);
    }
    // asin(z) = -i log(iz + sqrt(1 - z^2))
    let one_minus_z2 = Complex::new(1.0, 0.0) - z * z;
    let inner = Complex::new(-z.im, z.re) + one_minus_z2.sqrt();
    let lg = complex_log(inner);
    Complex::new(lg.im, -lg.re)
}

fn elementwise_predicate(name: &str, value: &Value) -> Value {
    let Some((dims, data)) = complex_parts(value) else {
        return Value::Logical(LogicalArray::from_column_major(
            value.dims(),
            vec![false; value.numel()],
        ));
    };
    let out: Vec<bool> = data
        .into_iter()
        .map(|z| match name {
            "isnan" => z.re.is_nan() || z.im.is_nan(),
            "isinf" => z.re.is_infinite() || z.im.is_infinite(),
            _ => z.is_finite(),
        })
        .collect();
    Value::Logical(LogicalArray::from_column_major(dims, out))
}

fn complex_build(re: &Value, im: Option<&Value>) -> Result<Value, AdytumError> {
    let (dims, re_data) = real_vec(re)?;
    let im_data = match im {
        Some(v) => real_vec(v)?.1,
        None => vec![0.0; re_data.len()],
    };
    if im_data.len() != re_data.len() {
        return Err(rt_error(
            "Adytum:DimensionsMismatch",
            "complex: argument sizes must match",
        ));
    }
    let data: Vec<Complex> = re_data
        .iter()
        .zip(im_data.iter())
        .map(|(&r, &i)| Complex::new(r, i))
        .collect();
    Ok(Value::Complex(
        adytum_core::ComplexArray::from_column_major(dims, data),
    ))
}

fn pairwise(name: &str, args: &[Value]) -> Result<Value, AdytumError> {
    let a = first_arg(args)?;
    let b = args
        .get(1)
        .ok_or_else(|| rt_error("Adytum:InvalidCall", format!("{name}: needs two arguments")))?;
    let (da, va) = real_vec(a)?;
    let (db, vb) = real_vec(b)?;
    let n = va.len().max(vb.len());
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let x = if va.len() == 1 {
            va[0]
        } else {
            va[i % va.len()]
        };
        let y = if vb.len() == 1 {
            vb[0]
        } else {
            vb[i % vb.len()]
        };
        if va.len() != 1 && vb.len() != 1 && va.len() != vb.len() {
            return Err(rt_error(
                "Adytum:DimensionsMismatch",
                format!("{name}: array sizes must match"),
            ));
        }
        out.push(if y == 0.0 {
            if name == "mod" { x } else { f64::NAN }
        } else {
            match name {
                "mod" => x - (x / y).floor() * y,
                _ => x - (x / y).trunc() * y,
            }
        });
    }
    let dims = if va.len() == 1 {
        db
    } else if da.numel() >= db.numel() {
        da
    } else {
        db
    };
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::new(dims.as_slice().to_vec()),
        out,
    )))
}

/// First non-singleton dimension (1-based), MATLAB's default reduction axis.
fn first_non_singleton(dims: &Dims) -> usize {
    dims.as_slice()
        .iter()
        .position(|&d| d != 1)
        .map(|i| i + 1)
        .unwrap_or(1)
}

/// Reduces column-major `data` along the 1-based dimension `dim`.
fn reduce_along(
    dims: &Dims,
    data: &[f64],
    dim: usize,
    init: f64,
    f: impl Fn(f64, f64) -> f64,
) -> (Dims, Vec<f64>) {
    let mut shape: Vec<usize> = dims.as_slice().to_vec();
    let nd = shape.len().max(dim).max(2);
    shape.resize(nd, 1);
    let d = dim - 1;
    let stride: usize = shape[..d].iter().product::<usize>();
    let len = shape[d];
    let outer: usize = shape[d + 1..].iter().product::<usize>();
    let mut out_dims = shape.clone();
    out_dims[d] = 1;
    let mut out = Vec::with_capacity(stride * outer);
    for o in 0..outer {
        for s in 0..stride {
            let mut acc = init;
            for k in 0..len {
                acc = f(acc, data[o * stride * len + k * stride + s]);
            }
            out.push(acc);
        }
    }
    (Dims::new(out_dims), out)
}

/// Parsed reduction options: `dim` scalar and/or `'all'`, `'omitnan'`,
/// `'includenan'` flags (later flags override earlier ones).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ReduceOpts {
    pub dim: Option<usize>,
    pub all: bool,
    pub omitnan: bool,
    /// None when neither 'omitnan' nor 'includenan' was given.
    pub nan_flag: Option<bool>,
}

pub(crate) fn parse_reduce_opts(args: &[Value], start: usize) -> Result<ReduceOpts, AdytumError> {
    let mut o = ReduceOpts::default();
    for v in args.iter().skip(start) {
        match v {
            Value::Char(c) => apply_reduce_flag(&mut o, &c.as_string())?,
            Value::String(a) if a.numel() >= 1 => apply_reduce_flag(&mut o, &a.data()[0])?,
            Value::Double(a) if a.numel() == 0 => {}
            _ => {
                if let Some(x) = v.as_f64() {
                    if !x.is_finite() || x < 1.0 || (x - x.round()).abs() > 1e-12 {
                        return Err(rt_error(
                            "Adytum:InvalidArgument",
                            "reduction dim must be a positive integer",
                        ));
                    }
                    o.dim = Some(x.round() as usize);
                } else {
                    return Err(rt_error(
                        "Adytum:InvalidArgument",
                        "reduction options must be a dim scalar or 'all'/'omitnan'/'includenan'",
                    ));
                }
            }
        }
    }
    if o.dim.is_some() && o.all {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "cannot combine 'all' with a reduction dimension",
        ));
    }
    Ok(o)
}

fn apply_reduce_flag(o: &mut ReduceOpts, flag: &str) -> Result<(), AdytumError> {
    match flag.to_lowercase().as_str() {
        "all" => o.all = true,
        "omitnan" => {
            o.omitnan = true;
            o.nan_flag = Some(true);
        }
        "includenan" => {
            o.omitnan = false;
            o.nan_flag = Some(false);
        }
        other => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                format!(
                    "unknown reduction flag '{other}' (expected 'all', 'omitnan' or 'includenan')"
                ),
            ));
        }
    }
    Ok(())
}

fn isnan_c(z: Complex) -> bool {
    z.re.is_nan() || z.im.is_nan()
}

fn table_text(v: &Value) -> Option<String> {
    match v {
        Value::Char(a) => Some(a.as_string()),
        Value::String(a) => a.data().first().cloned(),
        _ => None,
    }
}

fn table_text_list(v: &Value) -> Option<Vec<String>> {
    match v {
        Value::Cell(c) => {
            let mut out = Vec::with_capacity(c.numel());
            for item in c.data() {
                match item {
                    Value::Char(ch) => out.push(ch.as_string()),
                    Value::String(sa) => out.push(sa.data().first().cloned().unwrap_or_default()),
                    _ => return None,
                }
            }
            Some(out)
        }
        Value::String(sa) => Some(sa.data().to_vec()),
        Value::Char(a) => Some(vec![a.as_string()]),
        _ => None,
    }
}

fn table_default_column(kind: &str, r: usize) -> Result<Value, AdytumError> {
    match kind {
        "double" => Ok(Value::Double(NumericArray::from_column_major(
            Dims::matrix(r, 1),
            vec![0.0; r],
        ))),
        "single" => Ok(Value::Single(SingleArray::from_column_major(
            Dims::matrix(r, 1),
            vec![0.0f32; r],
        ))),
        "logical" => Ok(Value::Logical(LogicalArray::from_column_major(
            Dims::matrix(r, 1),
            vec![false; r],
        ))),
        "char" => Ok(Value::Char(CharArray::from_column_major(
            Dims::matrix(r, 1),
            vec![b' ' as u16; r],
        ))),
        "string" => Ok(Value::String(adytum_core::StringArray::from_column_major(
            Dims::matrix(r, 1),
            vec![String::new(); r],
        ))),
        "cell" => Ok(Value::Cell(CellArray::from_column_major(
            Dims::matrix(r, 1),
            vec![Value::empty_double(); r],
        ))),
        "categorical" => {
            let values = Value::Cell(CellArray::from_column_major(
                Dims::matrix(r, 1),
                vec![Value::Char(CharArray::row("")); r],
            ));
            let cats = Value::Cell(CellArray::from_column_major(Dims::matrix(1, 0), Vec::new()));
            Ok(Value::Struct(StructArray::from_column_major(
                Dims::scalar(),
                vec!["Categories".into(), "Values".into()],
                vec![cats, values],
            )))
        }
        "datetime" => Err(rt_error(
            "Adytum:Unsupported",
            "table: VariableTypes 'datetime' is not supported yet",
        )),
        other => {
            if let Some(kind) = IntKind::from_class(other) {
                return Ok(Value::Int(IntArray::from_column_major_saturating(
                    kind,
                    Dims::matrix(r, 1),
                    vec![0; r],
                )));
            }
            Err(rt_error(
                "Adytum:InvalidTableArgument",
                format!("table: unsupported VariableTypes '{other}'"),
            ))
        }
    }
}

fn table_by_size(args: &[Value]) -> Result<adytum_core::TableValue, AdytumError> {
    if args.len() % 2 != 0 {
        return Err(rt_error(
            "Adytum:InvalidTableArgument",
            "table: option/value pairs expected",
        ));
    }
    let mut r = 0usize;
    let mut c = 0usize;
    let mut has_size = false;
    let mut types: Vec<String> = Vec::new();
    let mut names: Option<Vec<String>> = None;
    let mut row_names: Option<Vec<String>> = None;
    let mut dim_names: Option<[String; 2]> = None;
    for pair in args.chunks(2) {
        let opt = table_text(&pair[0])
            .ok_or_else(|| {
                rt_error(
                    "Adytum:InvalidTableArgument",
                    "table: option name must be text",
                )
            })?
            .to_ascii_lowercase();
        match opt.as_str() {
            "size" => {
                let dims: Vec<f64> = match &pair[1] {
                    Value::Double(a) => a.data().to_vec(),
                    _ => {
                        return Err(rt_error(
                            "Adytum:InvalidTableArgument",
                            "table: Size must be a numeric 2-element vector",
                        ));
                    }
                };
                if dims.len() != 2 {
                    return Err(rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: Size must be [nrows nvars]",
                    ));
                }
                r = dims[0].max(0.0) as usize;
                c = dims[1].max(0.0) as usize;
                has_size = true;
            }
            "variabletypes" => {
                types = table_text_list(&pair[1]).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: VariableTypes must be a cell array of type names",
                    )
                })?;
            }
            "variablenames" => {
                names = Some(table_text_list(&pair[1]).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: VariableNames must be a cell array of names",
                    )
                })?);
            }
            "rownames" => {
                row_names = Some(table_text_list(&pair[1]).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: RowNames must be a cell array of names",
                    )
                })?);
            }
            "dimensionnames" => {
                let list = table_text_list(&pair[1]).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: DimensionNames must be a 2-element cell array",
                    )
                })?;
                if list.len() != 2 {
                    return Err(rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: DimensionNames must have 2 entries",
                    ));
                }
                dim_names = Some([list[0].clone(), list[1].clone()]);
            }
            other => {
                return Err(rt_error(
                    "Adytum:InvalidTableArgument",
                    format!("table: unsupported option '{other}' in Size form"),
                ));
            }
        }
    }
    if !has_size {
        return Err(rt_error(
            "Adytum:InvalidTableArgument",
            "table: options require a 'Size' option",
        ));
    }
    if types.is_empty() {
        types = vec!["double".to_string(); c];
    }
    if types.len() != c {
        return Err(rt_error(
            "Adytum:InvalidTableArgument",
            format!(
                "table: VariableTypes has {} entries, expected {}",
                types.len(),
                c
            ),
        ));
    }
    let mut columns = Vec::with_capacity(c);
    for t in &types {
        columns.push(table_default_column(t, r)?);
    }
    let names = names.unwrap_or_else(|| (1..=c).map(|i| format!("Var{i}")).collect());
    if names.len() != c {
        return Err(rt_error(
            "Adytum:InvalidTableArgument",
            format!(
                "table: VariableNames has {} entries, expected {}",
                names.len(),
                c
            ),
        ));
    }
    let mut table = adytum_core::TableValue::from_columns(names, columns)?;
    if let Some(rn) = row_names {
        table.set_row_names(rn)?;
    }
    if let Some(dn) = dim_names {
        table.dimension_names = dn;
    }
    Ok(table)
}

fn table_ctor(args: &[Value]) -> Result<adytum_core::TableValue, AdytumError> {
    use adytum_core::TableValue;
    const OPTS: &[&str] = &[
        "VariableNames",
        "RowNames",
        "DimensionNames",
        "VariableDescriptions",
        "VariableUnits",
        "VariableNamingRule",
        "Size",
        "VariableTypes",
    ];
    let opt_name = |v: &Value| -> Option<String> {
        table_text(v).filter(|t| OPTS.iter().any(|o| o.eq_ignore_ascii_case(t)))
    };
    if args.is_empty() {
        return Ok(TableValue::empty());
    }
    if let Some(first) = opt_name(&args[0]) {
        if first.eq_ignore_ascii_case("Size") {
            return table_by_size(args);
        }
        return Err(rt_error(
            "Adytum:InvalidTableArgument",
            "table: option list requires a leading 'Size' option",
        ));
    }
    // Strip trailing option/value pairs: option names are text values in OPTS.
    let mut split = args.len();
    let mut opts: Vec<(String, Value)> = Vec::new();
    while split >= 2 {
        if let Some(name) = opt_name(&args[split - 2]) {
            opts.push((name.to_ascii_lowercase(), args[split - 1].clone()));
            split -= 2;
        } else {
            break;
        }
    }
    opts.reverse();
    let vars = &args[..split];
    if vars.is_empty() {
        if opts.is_empty() {
            return Ok(TableValue::empty());
        }
        return Err(rt_error(
            "Adytum:InvalidTableArgument",
            "table: options given without any variables",
        ));
    }
    let k = vars.len();
    let mut names: Vec<String> = (1..=k).map(|i| format!("Var{i}")).collect();
    let mut row_names: Option<Vec<String>> = None;
    let mut dim_names: Option<[String; 2]> = None;
    let mut descs: Option<Vec<String>> = None;
    let mut units: Option<Vec<String>> = None;
    let mut naming_rule = "preserve".to_string();
    for (opt, val) in &opts {
        match opt.as_str() {
            "variablenames" => {
                let list = table_text_list(val).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: VariableNames must be a cell array of character vectors",
                    )
                })?;
                if list.len() != k {
                    return Err(rt_error(
                        "Adytum:InvalidTableArgument",
                        format!(
                            "table: VariableNames has {} entries, expected {}",
                            list.len(),
                            k
                        ),
                    ));
                }
                names = list;
            }
            "rownames" => {
                row_names = Some(table_text_list(val).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: RowNames must be a cell array of character vectors",
                    )
                })?);
            }
            "dimensionnames" => {
                let list = table_text_list(val).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: DimensionNames must be a 2-element cell array",
                    )
                })?;
                if list.len() != 2 {
                    return Err(rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: DimensionNames must have 2 entries",
                    ));
                }
                dim_names = Some([list[0].clone(), list[1].clone()]);
            }
            "variabledescriptions" => {
                descs = Some(table_text_list(val).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: VariableDescriptions must be a cell array",
                    )
                })?);
            }
            "variableunits" => {
                units = Some(table_text_list(val).ok_or_else(|| {
                    rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: VariableUnits must be a cell array",
                    )
                })?);
            }
            "variablenamingrule" => {
                naming_rule = table_text(val).unwrap_or_default().to_ascii_lowercase();
                if naming_rule != "preserve" && naming_rule != "modified" {
                    return Err(rt_error(
                        "Adytum:InvalidTableArgument",
                        "table: VariableNamingRule must be 'preserve' or 'modified'",
                    ));
                }
            }
            other => {
                return Err(rt_error(
                    "Adytum:InvalidTableArgument",
                    format!("table: unsupported option '{other}'"),
                ));
            }
        }
    }
    if naming_rule == "modified" {
        let mut used: Vec<String> = Vec::new();
        let mut cleaned = Vec::with_capacity(k);
        for n in &names {
            let v = adytum_core::tables::make_valid_varname(n, &used);
            used.push(v.clone());
            cleaned.push(v);
        }
        names = cleaned;
    }
    let mut table = if naming_rule == "preserve" {
        TableValue::from_columns_preserve(names, vars.to_vec())?
    } else {
        TableValue::from_columns(names, vars.to_vec())?
    };
    if let Some(rn) = row_names {
        table.set_row_names(rn)?;
    }
    if let Some(dn) = dim_names {
        table.dimension_names = dn;
    }
    if let Some(d) = descs {
        if !d.is_empty() && d.len() != k {
            return Err(rt_error(
                "Adytum:InvalidTableArgument",
                "table: VariableDescriptions must have one entry per variable",
            ));
        }
        table.descriptions = d;
    }
    if let Some(u) = units {
        if !u.is_empty() && u.len() != k {
            return Err(rt_error(
                "Adytum:InvalidTableArgument",
                "table: VariableUnits must have one entry per variable",
            ));
        }
        table.units = u;
    }
    Ok(table)
}

fn reduction(name: &str, args: &[Value]) -> Result<Value, AdytumError> {
    let value = first_arg(args)?;
    if let Value::Int(a) = value {
        let opts = parse_reduce_opts(args, 1)?;
        let is_sum = name == "sum";
        let identity: i64 = if is_sum { 0 } else { 1 };
        let dims = a.dims().clone();
        if dims.numel() == 0
            && dims.as_slice().iter().all(|&d| d == 0)
            && opts.dim.is_none()
            && !opts.all
        {
            return Ok(Value::Int(IntArray::from_column_major_saturating(
                a.kind(),
                Dims::scalar(),
                vec![identity],
            )));
        }
        if opts.all {
            let acc = a.data().iter().fold(identity, |acc, &x| {
                if is_sum {
                    acc.saturating_add(x)
                } else {
                    acc.saturating_mul(x)
                }
            });
            return Ok(Value::Int(IntArray::from_column_major_saturating(
                a.kind(),
                Dims::scalar(),
                vec![acc],
            )));
        }
        let dim = opts.dim.unwrap_or_else(|| first_non_singleton(&dims));
        let mut shape: Vec<usize> = dims.as_slice().to_vec();
        let nd = shape.len().max(dim).max(2);
        shape.resize(nd, 1);
        let d = dim - 1;
        let stride: usize = shape[..d].iter().product::<usize>();
        let len = shape[d];
        let outer: usize = shape[d + 1..].iter().product::<usize>();
        let mut out_dims = shape.clone();
        out_dims[d] = 1;
        let mut out = Vec::with_capacity(stride * outer);
        for o in 0..outer {
            for s in 0..stride {
                let mut acc = identity;
                for k in 0..len {
                    let x = a.data()[o * stride * len + k * stride + s];
                    acc = if is_sum {
                        acc.saturating_add(x)
                    } else {
                        acc.saturating_mul(x)
                    };
                }
                out.push(acc);
            }
        }
        return Ok(Value::Int(IntArray::from_column_major_saturating(
            a.kind(),
            Dims::new(out_dims),
            out,
        )));
    }
    if matches!(value, Value::Complex(_)) {
        return reduction_complex(name, args, value);
    }
    let (dims, data) = real_vec(value)?;
    let opts = parse_reduce_opts(args, 1)?;
    let is_sum = name == "sum";
    let identity = if is_sum { 0.0 } else { 1.0 };
    if dims.numel() == 0
        && dims.as_slice().iter().all(|&d| d == 0)
        && opts.dim.is_none()
        && !opts.all
    {
        return Ok(Value::scalar(identity));
    }
    if opts.all {
        let acc = data
            .iter()
            .filter(|x| !(opts.omitnan && x.is_nan()))
            .fold(identity, |acc, &x| if is_sum { acc + x } else { acc * x });
        return Ok(Value::scalar(acc));
    }
    let dim = opts.dim.unwrap_or_else(|| first_non_singleton(&dims));
    let (out_dims, out) = reduce_along(&dims, &data, dim, identity, |a, b| {
        if opts.omitnan && b.is_nan() {
            a
        } else if is_sum {
            a + b
        } else {
            a * b
        }
    });
    Ok(Value::Double(NumericArray::from_column_major(
        out_dims, out,
    )))
}

fn cumsum(args: &[Value]) -> Result<Value, AdytumError> {
    let value = first_arg(args)?;
    if let Some(v) = args.get(1) {
        if matches!(v, Value::Char(_) | Value::String(_)) {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "cumsum does not support nan flags such as 'omitnan'",
            ));
        }
    }
    if matches!(value, Value::Complex(_)) {
        return cumsum_complex(args, value);
    }
    if let Value::Int(a) = value {
        let dims = a.dims().clone();
        let dim = args
            .get(1)
            .and_then(Value::as_f64)
            .map(|d| d.max(1.0) as usize)
            .unwrap_or_else(|| first_non_singleton(&dims));
        let mut shape: Vec<usize> = dims.as_slice().to_vec();
        let nd = shape.len().max(dim).max(2);
        shape.resize(nd, 1);
        let d = dim - 1;
        let stride: usize = shape[..d].iter().product::<usize>();
        let len = shape[d];
        let outer: usize = shape[d + 1..].iter().product::<usize>();
        let mut out = vec![0i64; a.data().len()];
        for o in 0..outer {
            for s2 in 0..stride {
                let mut acc = 0i64;
                for k in 0..len {
                    let idx = o * stride * len + k * stride + s2;
                    acc = acc.saturating_add(a.data()[idx]);
                    out[idx] = acc;
                }
            }
        }
        return Ok(Value::Int(IntArray::from_column_major_saturating(
            a.kind(),
            Dims::new(shape),
            out,
        )));
    }
    let (dims, data) = real_vec(value)?;
    let dim = args
        .get(1)
        .and_then(Value::as_f64)
        .map(|d| d.max(1.0) as usize)
        .unwrap_or_else(|| first_non_singleton(&dims));
    let mut shape: Vec<usize> = dims.as_slice().to_vec();
    let nd = shape.len().max(dim).max(2);
    shape.resize(nd, 1);
    let d = dim - 1;
    let stride: usize = shape[..d].iter().product::<usize>();
    let len = shape[d];
    let outer: usize = shape[d + 1..].iter().product::<usize>();
    let mut out = vec![0.0; data.len()];
    for o in 0..outer {
        for s in 0..stride {
            let mut acc = 0.0;
            for k in 0..len {
                let idx = o * stride * len + k * stride + s;
                acc += data[idx];
                out[idx] = acc;
            }
        }
    }
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::new(shape),
        out,
    )))
}

fn mean(args: &[Value]) -> Result<Value, AdytumError> {
    let value = first_arg(args)?;
    if matches!(value, Value::Complex(_)) {
        return mean_complex(args, value);
    }
    let (dims, data) = real_vec(value)?;
    let opts = parse_reduce_opts(args, 1)?;
    if dims.numel() == 0
        && dims.as_slice().iter().all(|&d| d == 0)
        && opts.dim.is_none()
        && !opts.all
    {
        return Ok(Value::scalar(f64::NAN));
    }
    if opts.all {
        let (sum, cnt) = data
            .iter()
            .filter(|x| !(opts.omitnan && x.is_nan()))
            .fold((0.0, 0.0), |(s, c), &x| (s + x, c + 1.0));
        return Ok(Value::scalar(if cnt == 0.0 { f64::NAN } else { sum / cnt }));
    }
    let dim = opts.dim.unwrap_or_else(|| first_non_singleton(&dims));
    if !opts.omitnan {
        let count = dims.as_slice().get(dim - 1).copied().unwrap_or(1) as f64;
        let (out_dims, out) = reduce_along(&dims, &data, dim, 0.0, |a, b| a + b);
        let scaled: Vec<f64> = out
            .into_iter()
            .map(|x| if count == 0.0 { f64::NAN } else { x / count })
            .collect();
        return Ok(Value::Double(NumericArray::from_column_major(
            out_dims, scaled,
        )));
    }
    let (out_dims, sums) = reduce_along(
        &dims,
        &data,
        dim,
        0.0,
        |a, b| {
            if b.is_nan() { a } else { a + b }
        },
    );
    let (_, counts) = reduce_along(
        &dims,
        &data,
        dim,
        0.0,
        |a, b| {
            if b.is_nan() { a } else { a + 1.0 }
        },
    );
    let scaled: Vec<f64> = sums
        .into_iter()
        .zip(counts)
        .map(|(s, c)| if c == 0.0 { f64::NAN } else { s / c })
        .collect();
    Ok(Value::Double(NumericArray::from_column_major(
        out_dims, scaled,
    )))
}

fn preserve_int_value(source: &Value, value: Value) -> Value {
    if let Value::Int(a) = source {
        if let Value::Double(d) = &value {
            return Value::Int(IntArray::from_column_major_saturating(
                a.kind(),
                d.dims().clone(),
                d.data()
                    .iter()
                    .map(|&x| if x.is_nan() { 0 } else { x.round() as i64 })
                    .collect(),
            ));
        }
    }
    value
}

/// Serial day numbers for each element of a `datetime` struct array; NaT -> NaN.
fn datetime_elem_serials(st: &StructArray) -> Vec<f64> {
    let nf = st.nfields();
    let get = |i: usize, name: &str| -> f64 {
        st.slot_of(name)
            .and_then(|slot| st.data().get(i * nf + slot))
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0)
    };
    let nat_slot = st.slot_of("NaT");
    (0..st.numel())
        .map(|i| {
            if let Some(slot) = nat_slot {
                let nat_val = st.data().get(i * nf + slot);
                let is_nat = match nat_val {
                    Some(Value::Cell(c)) => (if c.numel() == 1 {
                        c.data().first()
                    } else {
                        c.data().get(i)
                    })
                    .map(|v| v.as_f64().unwrap_or(0.0) != 0.0)
                    .unwrap_or(false),
                    Some(Value::Logical(l)) => (if l.numel() == 1 {
                        l.data().first()
                    } else {
                        l.data().get(i)
                    })
                    .copied()
                    .unwrap_or(false),
                    Some(Value::Double(a)) => (if a.numel() == 1 {
                        a.data().first()
                    } else {
                        a.data().get(i)
                    })
                    .map(|&v| v != 0.0)
                    .unwrap_or(false),
                    _ => false,
                };
                if is_nat {
                    return f64::NAN;
                }
            }
            let (mut y, mut m) = (get(i, "Year"), get(i, "Month"));
            if m <= 2.0 {
                y -= 1.0;
                m += 12.0;
            }
            let a = (y / 100.0).floor();
            let b = 2.0 - a + (a / 4.0).floor();
            let jd =
                (365.25 * (y + 4716.0)).floor() + (30.6001 * (m + 1.0)).floor() + get(i, "Day") + b
                    - 1524.5;
            jd - 1721058.5
                + (get(i, "Hour") + get(i, "Minute") / 60.0 + get(i, "Second") / 3600.0) / 24.0
        })
        .collect()
}

/// min/max of datetime arrays: reduce on serial day numbers (ignoring NaT by
/// default) and recreate the winning datetime elements from the input struct
/// array, so no serial-to-calendar round trip is needed.
fn minmax_datetime(name: &str, args: &[Value]) -> Result<(Value, Value), AdytumError> {
    let Value::Struct(st) = first_arg(args)? else {
        unreachable!()
    };
    let dims = st.dims().clone();
    let serials = datetime_elem_serials(st);
    let mut num_args = Vec::with_capacity(args.len());
    num_args.push(Value::Double(NumericArray::from_column_major(
        dims.clone(),
        serials.clone(),
    )));

    // Two-argument elementwise form: min(dt1, dt2) / max(dt1, dt2).
    if let Some(second) = args.get(1) {
        let is_flag = matches!(second, Value::Char(_) | Value::String(_));
        let is_empty = matches!(second, Value::Double(a) if a.numel() == 0);
        if !is_flag && !is_empty {
            if let Value::Struct(sb) = second {
                if adytum_core::is_datetime_struct(sb) {
                    num_args.push(Value::Double(NumericArray::from_column_major(
                        sb.dims().clone(),
                        datetime_elem_serials(sb),
                    )));
                } else {
                    num_args.push(second.clone());
                }
            } else {
                num_args.push(second.clone());
            }
            let (val, idx) = minmax(name, &num_args)?;
            if let Value::Struct(sb) = second {
                if adytum_core::is_datetime_struct(sb) && sb.fields() == st.fields() {
                    let serials_b = datetime_elem_serials(sb);
                    let is_min = name == "min";
                    let n = serials.len().max(serials_b.len());
                    let out_dims = if serials.len() >= serials_b.len() {
                        dims
                    } else {
                        sb.dims().clone()
                    };
                    let nf = st.nfields();
                    let mut data = Vec::with_capacity(n * nf);
                    for i in 0..n {
                        let x = serials[if serials.len() == 1 {
                            0
                        } else {
                            i % serials.len()
                        }];
                        let y = serials_b[if serials_b.len() == 1 {
                            0
                        } else {
                            i % serials_b.len()
                        }];
                        let pick_x = if x.is_nan() {
                            false
                        } else if y.is_nan() {
                            true
                        } else if is_min {
                            x <= y
                        } else {
                            x >= y
                        };
                        let (src, si) = if pick_x {
                            (st, if st.numel() == 1 { 0 } else { i % st.numel() })
                        } else {
                            (sb, if sb.numel() == 1 { 0 } else { i % sb.numel() })
                        };
                        for f in 0..nf {
                            data.push(src.data()[si * nf + f].clone());
                        }
                    }
                    return Ok((
                        Value::Struct(StructArray::from_column_major(
                            out_dims,
                            st.fields().to_vec(),
                            data,
                        )),
                        Value::Double(NumericArray::from_column_major(
                            val.dims().clone(),
                            vec![1.0; n],
                        )),
                    ));
                }
            }
            return Ok((val, idx));
        }
    }

    num_args.extend_from_slice(&args[1..]);
    let (val, idx) = minmax(name, &num_args)?;
    let (Value::Double(out), Value::Double(idxs)) = (&val, &idx) else {
        return Ok((val, idx));
    };
    let out_dims = out.dims().clone();
    let nf = st.nfields();
    let mut data = Vec::with_capacity(out.numel() * nf);
    let opts = parse_reduce_opts(args, 1)?;
    let shape = dims.as_slice().to_vec();
    let (stride, len) = if opts.all {
        (1usize, dims.numel())
    } else {
        let dim = opts.dim.unwrap_or_else(|| first_non_singleton(&dims));
        let nd = shape.len().max(dim).max(2);
        let mut full = shape.clone();
        full.resize(nd, 1);
        let d = dim - 1;
        (full[..d].iter().product::<usize>(), full[d])
    };
    for (oi, &pick) in idxs.data().iter().enumerate() {
        let k = if pick.is_finite() {
            (pick.round() as usize).saturating_sub(1)
        } else {
            0
        };
        let flat = if opts.all {
            k
        } else {
            let s = oi % stride.max(1);
            let o = oi / stride.max(1);
            o * stride.max(1) * len + k * stride.max(1) + s
        }
        .min(st.numel().saturating_sub(1));
        for f in 0..nf {
            data.push(st.data()[flat * nf + f].clone());
        }
    }
    Ok((
        Value::Struct(StructArray::from_column_major(
            out_dims,
            st.fields().to_vec(),
            data,
        )),
        idx,
    ))
}

fn minmax(name: &str, args: &[Value]) -> Result<(Value, Value), AdytumError> {
    let value = first_arg(args)?;
    if matches!(value, Value::Complex(_)) {
        return minmax_complex(name, args);
    }
    if let Value::Struct(st) = value {
        if adytum_core::is_datetime_struct(st) {
            return minmax_datetime(name, args);
        }
    }
    let (dims, data) = real_vec(value)?;
    let is_min = name == "min";
    // max(A, B): elementwise when B is a non-empty numeric argument.
    if let Some(second) = args.get(1) {
        let is_flag = matches!(second, Value::Char(_) | Value::String(_));
        let is_empty_double = matches!(second, Value::Double(a) if a.numel() == 0);
        if !is_empty_double && !is_flag {
            let (db, dbb) = real_vec(second)?;
            if !dbb.is_empty() {
                let n = data.len().max(dbb.len());
                let mut out = Vec::with_capacity(n);
                let mut idx = Vec::with_capacity(n);
                for i in 0..n {
                    let x = data[if data.len() == 1 { 0 } else { i % data.len() }];
                    let y = dbb[if dbb.len() == 1 { 0 } else { i % dbb.len() }];
                    let pick_x = if x.is_nan() {
                        false
                    } else if y.is_nan() {
                        true
                    } else if is_min {
                        x <= y
                    } else {
                        x >= y
                    };
                    out.push(if pick_x { x } else { y });
                    idx.push(1.0);
                }
                let out_dims = if data.len() >= dbb.len() { dims } else { db };
                let first_val = preserve_int_value(
                    value,
                    Value::Double(NumericArray::from_column_major(out_dims.clone(), out)),
                );
                return Ok((
                    first_val,
                    Value::Double(NumericArray::from_column_major(out_dims, idx)),
                ));
            }
        }
    }
    if dims.numel() == 0 {
        return Ok((Value::empty_double(), Value::empty_double()));
    }
    let opts = parse_reduce_opts(args, 1)?;
    let skip_nan = opts.nan_flag.unwrap_or(true);
    if opts.all {
        let (best, bi) = pick_minmax(&data, is_min, skip_nan);
        return Ok((Value::scalar(best), Value::scalar(bi)));
    }
    let dim = opts.dim.unwrap_or_else(|| first_non_singleton(&dims));
    let mut shape: Vec<usize> = dims.as_slice().to_vec();
    let nd = shape.len().max(dim).max(2);
    shape.resize(nd, 1);
    let d = dim - 1;
    let len = shape[d];
    let stride: usize = shape[..d].iter().product::<usize>();
    let outer: usize = shape[d + 1..].iter().product::<usize>();
    let mut out_dims = shape.clone();
    out_dims[d] = 1;
    let mut vals = vec![f64::NAN; stride * outer];
    let mut idxs = vec![1.0; stride * outer];
    for o in 0..outer {
        for s in 0..stride {
            let oi = o * stride + s;
            let mut line = Vec::with_capacity(len);
            for kk in 0..len {
                line.push(data[o * stride * len + kk * stride + s]);
            }
            let (best, bi) = pick_minmax(&line, is_min, skip_nan);
            vals[oi] = best;
            idxs[oi] = bi;
        }
    }
    let first_val = preserve_int_value(
        value,
        Value::Double(NumericArray::from_column_major(
            Dims::new(out_dims.clone()),
            vals,
        )),
    );
    Ok((
        first_val,
        Value::Double(NumericArray::from_column_major(Dims::new(out_dims), idxs)),
    ))
}

/// Picks the min/max (skipping NaN when `skip_nan`) and its 1-based index.
fn pick_minmax(data: &[f64], is_min: bool, skip_nan: bool) -> (f64, f64) {
    let mut best = f64::NAN;
    let mut bi = 1.0f64;
    let mut force_nan = false;
    let mut nan_idx = 1.0f64;
    for (i, &v) in data.iter().enumerate() {
        if v.is_nan() {
            if skip_nan {
                continue;
            }
            if !force_nan {
                force_nan = true;
                nan_idx = (i + 1) as f64;
            }
            continue;
        }
        if best.is_nan() || (if is_min { v < best } else { v > best }) {
            best = v;
            bi = (i + 1) as f64;
        }
    }
    if force_nan {
        (f64::NAN, nan_idx)
    } else {
        (best, bi)
    }
}

fn find(args: &[Value]) -> Result<Value, AdytumError> {
    let raw = first_arg(args)?;
    let dense;
    let value = if let Value::Sparse(sp) = raw {
        let (rows, cols, re, im) = sp.to_dense();
        dense = if im.iter().any(|&x| x != 0.0) {
            Value::Complex(ComplexArray::from_column_major(
                Dims::matrix(rows, cols),
                re.into_iter()
                    .zip(im)
                    .map(|(a, b)| Complex::new(a, b))
                    .collect(),
            ))
        } else {
            Value::Double(NumericArray::from_column_major(
                Dims::matrix(rows, cols),
                re,
            ))
        };
        &dense
    } else {
        raw
    };
    let (dims, data) = real_vec(value)?;
    let mut idx = Vec::new();
    for (i, &v) in data.iter().enumerate() {
        if v != 0.0 {
            idx.push((i + 1) as f64);
        }
    }
    // find(X, k [, 'first'|'last']): limit to k results from either end.
    if let Some(k) = args.get(1).and_then(Value::as_f64) {
        let k = k.max(0.0) as usize;
        let direction = args
            .get(2)
            .map(|v| match v {
                Value::Char(a) => a.as_string(),
                _ => String::new(),
            })
            .unwrap_or_else(|| "first".to_string());
        if direction == "last" {
            let skip = idx.len().saturating_sub(k);
            idx.drain(..skip);
        } else {
            idx.truncate(k);
        }
    }
    let n = idx.len();
    if dims.rows() == 1 {
        return Ok(Value::Double(NumericArray::from_column_major(
            Dims::matrix(1, n),
            idx,
        )));
    }
    if dims.cols() == 1 {
        return Ok(Value::Double(NumericArray::from_column_major(
            Dims::matrix(n, 1),
            idx,
        )));
    }
    // 2-D: return row indices when nout == 1 per MATLAB (single linear index
    // for row vectors, but for matrices MATLAB returns [row col]).
    let _ = n;
    let mut linear = Vec::new();
    for (i, &v) in data.iter().enumerate() {
        if v != 0.0 {
            linear.push((i + 1) as f64);
        }
    }
    Ok(Value::Double(NumericArray::from_column_major(
        Dims::matrix(linear.len(), 1),
        linear,
    )))
}

fn cast_float(value: &Value, name: &str) -> Value {
    if let Value::Struct(st) = value {
        if adytum_core::is_categorical_struct(st) {
            let cats: Vec<String> = st
                .slot_of("Categories")
                .and_then(|i| st.data().get(i))
                .map(|v| match v {
                    Value::Cell(c) => c
                        .data()
                        .iter()
                        .map(|e| match e {
                            Value::Char(a) => a.as_string(),
                            Value::String(a) => a.data().first().cloned().unwrap_or_default(),
                            _ => String::new(),
                        })
                        .collect(),
                    Value::String(a) => a.data().to_vec(),
                    Value::Char(a) => vec![a.as_string()],
                    _ => Vec::new(),
                })
                .unwrap_or_default();
            let (dims, vals): (Dims, Vec<f64>) = st
                .slot_of("Values")
                .and_then(|i| st.data().get(i))
                .map(|v| match v {
                    Value::Cell(c) => {
                        let data = c
                            .data()
                            .iter()
                            .map(|e| {
                                let text = match e {
                                    Value::Char(a) => a.as_string(),
                                    Value::String(a) => {
                                        a.data().first().cloned().unwrap_or_default()
                                    }
                                    _ => String::new(),
                                };
                                match cats.iter().position(|c| c == &text) {
                                    Some(pos) => (pos + 1) as f64,
                                    None => f64::NAN,
                                }
                            })
                            .collect();
                        (c.dims().clone(), data)
                    }
                    Value::String(a) => {
                        let data = a
                            .data()
                            .iter()
                            .map(|text| match cats.iter().position(|c| c == text) {
                                Some(pos) => (pos + 1) as f64,
                                None => f64::NAN,
                            })
                            .collect();
                        (a.dims().clone(), data)
                    }
                    _ => (Dims::scalar(), vec![f64::NAN]),
                })
                .unwrap_or((Dims::scalar(), vec![f64::NAN]));
            return Value::Double(NumericArray::from_column_major(dims, vals));
        }
    }
    if let Value::String(a) = value {
        let data: Vec<f64> = a
            .data()
            .iter()
            .map(|s| {
                if s.is_empty() || s == crate::strings::MISSING_STRING {
                    return f64::NAN;
                }
                let t = s.trim();
                if t.eq_ignore_ascii_case("inf") || t.eq_ignore_ascii_case("+inf") {
                    return f64::INFINITY;
                }
                if t.eq_ignore_ascii_case("-inf") {
                    return f64::NEG_INFINITY;
                }
                if t.eq_ignore_ascii_case("nan") {
                    return f64::NAN;
                }
                t.parse::<f64>().unwrap_or(f64::NAN)
            })
            .collect();
        return if name == "single" {
            Value::Single(SingleArray::from_column_major(
                a.dims().clone(),
                data.iter().map(|&x| x as f32).collect(),
            ))
        } else {
            Value::Double(NumericArray::from_column_major(a.dims().clone(), data))
        };
    }
    let Some((dims, data)) = complex_parts(value) else {
        return value.clone();
    };
    if name == "single" {
        Value::Single(SingleArray::from_column_major(
            dims.clone(),
            data.iter().map(|z| z.re as f32).collect(),
        ))
    } else if data.iter().any(|z| z.im != 0.0) {
        Value::Complex(adytum_core::ComplexArray::from_column_major(dims, data))
    } else {
        Value::Double(NumericArray::from_column_major(
            dims,
            data.iter().map(|z| z.re).collect(),
        ))
    }
}

fn cast_logical(value: &Value) -> Value {
    match value {
        Value::Logical(_) => value.clone(),
        _ => {
            let dims = value.dims();
            let data: Vec<bool> = match value {
                Value::Double(a) => a.data().iter().map(|&x| x != 0.0).collect(),
                Value::Complex(a) => a
                    .data()
                    .iter()
                    .map(|z| z.re != 0.0 || z.im != 0.0)
                    .collect(),
                Value::Single(a) => a.data().iter().map(|&x| x != 0.0).collect(),
                Value::Int(a) => a.data().iter().map(|&x| x != 0).collect(),
                Value::Char(a) => a.data().iter().map(|&x| x != 0).collect(),
                _ => vec![false; value.numel()],
            };
            Value::Logical(LogicalArray::from_column_major(dims, data))
        }
    }
}

fn cast_char(value: &Value) -> Value {
    if let Value::Struct(st) = value {
        if adytum_core::is_categorical_struct(st) {
            if let Some(slot) = st.slot_of("Values") {
                if let Some(Value::Cell(cell)) = st.data().get(slot) {
                    let rows: Vec<String> = cell
                        .data()
                        .iter()
                        .map(|e| match e {
                            Value::Char(a) => a.as_string(),
                            Value::String(a) => a.data().first().cloned().unwrap_or_default(),
                            _ => String::new(),
                        })
                        .collect();
                    if rows.len() == 1 {
                        return Value::Char(CharArray::row(&rows[0]));
                    }
                    let maxlen = rows
                        .iter()
                        .map(|r| r.encode_utf16().count())
                        .max()
                        .unwrap_or(0);
                    let nrows = rows.len();
                    let mut units = vec![32u16; nrows * maxlen];
                    for (r, text) in rows.iter().enumerate() {
                        for (j, u) in text.encode_utf16().enumerate() {
                            units[r + j * nrows] = u;
                        }
                    }
                    return Value::Char(CharArray::from_column_major(
                        Dims::matrix(nrows, maxlen),
                        units,
                    ));
                }
            }
        }
    }
    match value {
        Value::Char(_) => value.clone(),
        Value::Double(a) => {
            let units: Vec<u16> = a
                .data()
                .iter()
                .map(|&x| {
                    if x.is_finite() && x >= 0.0 {
                        (x as u32).min(0xFFFF) as u16
                    } else {
                        0
                    }
                })
                .collect();
            Value::Char(CharArray::from_column_major(a.dims().clone(), units))
        }
        other => {
            let dims = other.dims();
            let units = vec![0u16; dims.numel()];
            Value::Char(CharArray::from_column_major(dims, units))
        }
    }
}

fn cast_int(value: &Value, kind: IntKind) -> Value {
    let dims = value.dims();
    let nums: Vec<i64> = match value {
        Value::Double(a) => a.data().iter().map(|&x| x.round() as i64).collect(),
        Value::Complex(a) => a.data().iter().map(|z| z.re.round() as i64).collect(),
        Value::Single(a) => a
            .data()
            .iter()
            .map(|&x| (x as f64).round() as i64)
            .collect(),
        Value::Int(a) => a.data().to_vec(),
        Value::Logical(a) => a.data().iter().map(|&b| i64::from(b)).collect(),
        Value::Char(a) => a.data().iter().map(|&u| u as i64).collect(),
        _ => vec![0; dims.numel()],
    };
    Value::Int(adytum_core::IntArray::from_column_major_saturating(
        kind, dims, nums,
    ))
}

/// Multi-output `find`: returns `[row, col, value]` (linear scan order).
fn find_multi(args: &[Value], nout: usize) -> Result<Vec<Value>, AdytumError> {
    let raw = first_arg(args)?;
    let dense;
    let value = if let Value::Sparse(sp) = raw {
        let (rows, cols, re, im) = sp.to_dense();
        dense = if im.iter().any(|&x| x != 0.0) {
            Value::Complex(ComplexArray::from_column_major(
                Dims::matrix(rows, cols),
                re.into_iter()
                    .zip(im)
                    .map(|(a, b)| Complex::new(a, b))
                    .collect(),
            ))
        } else {
            Value::Double(NumericArray::from_column_major(
                Dims::matrix(rows, cols),
                re,
            ))
        };
        &dense
    } else {
        raw
    };
    let (dims, data) = real_vec(value)?;
    let rows = dims.rows().max(1);
    let mut hits: Vec<usize> = data
        .iter()
        .enumerate()
        .filter(|(_, v)| **v != 0.0)
        .map(|(i, _)| i)
        .collect();
    if let Some(k) = args.get(1).and_then(Value::as_f64) {
        let k = k.max(0.0) as usize;
        let direction = args
            .get(2)
            .map(|v| match v {
                Value::Char(a) => a.as_string(),
                _ => String::new(),
            })
            .unwrap_or_else(|| "first".to_string());
        if direction == "last" {
            let skip = hits.len().saturating_sub(k);
            hits.drain(..skip);
        } else {
            hits.truncate(k);
        }
    }
    let r: Vec<f64> = hits.iter().map(|&i| (i % rows + 1) as f64).collect();
    let c: Vec<f64> = hits.iter().map(|&i| (i / rows + 1) as f64).collect();
    let v: Vec<f64> = hits.iter().map(|&i| data[i]).collect();
    let n = hits.len();
    let col = |data: Vec<f64>| {
        Value::Double(NumericArray::from_column_major(
            Dims::matrix(n.max(1), 1),
            if data.is_empty() { vec![0.0] } else { data },
        ))
    };
    let mut out = vec![col(r), col(c)];
    if nout >= 3 {
        out.push(col(v));
    }
    Ok(out)
}

fn format_significant(x: f64, prec: usize) -> String {
    if x == 0.0 {
        return "0".to_string();
    }
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Inf" } else { "-Inf" }.to_string();
    }
    let p = prec.max(1) as i32;
    let exp = x.abs().log10().floor() as i32;
    if exp >= p || exp < -4 {
        let s = format!("{:.*e}", (p - 1) as usize, x);
        if let Some((mant, e)) = s.split_once('e') {
            let ev: i32 = e.parse().unwrap_or(0);
            let mut mant = mant.to_string();
            if mant.contains('.') {
                while mant.ends_with('0') {
                    mant.pop();
                }
                if mant.ends_with('.') {
                    mant.pop();
                }
            }
            return format!("{mant}e{ev:+03}");
        }
        return s;
    }
    let dec = (p - 1 - exp).max(0) as usize;
    let mut s = format!("{:.*}", dec, x);
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    s
}

fn num2str_precision(value: &Value, prec: usize) -> Value {
    match value {
        Value::Double(a) if a.numel() == 1 => {
            Value::Char(CharArray::row(&format_significant(a.data()[0], prec)))
        }
        Value::Double(a) => num2str_matrix(a.dims(), a.data(), Some(prec)),
        other => Value::Char(CharArray::row(&display::format_value(
            other,
            display::Format::Short,
        ))),
    }
}

fn num2str_matrix(dims: &Dims, data: &[f64], prec: Option<usize>) -> Value {
    let rows = dims.rows();
    let cols = dims.cols();
    if rows == 0 || cols == 0 {
        return Value::Char(CharArray::row(""));
    }
    let fmt = |x: f64| -> String {
        if let Some(p) = prec {
            format_significant(x, p)
        } else if x.fract() == 0.0 && x.abs() < 1e15 {
            format!("{}", x as i64)
        } else {
            format_significant(x, 5)
        }
    };
    if rows == 1 {
        let parts: Vec<String> = (0..cols).map(|c| fmt(data[c])).collect();
        return Value::Char(CharArray::row(&parts.join("  ")));
    }
    let row_strings: Vec<String> = if cols == 1 {
        (0..rows).map(|r| fmt(data[r])).collect()
    } else {
        (0..rows)
            .map(|r| {
                (0..cols)
                    .map(|c| fmt(data[r + c * rows]))
                    .collect::<Vec<_>>()
                    .join("  ")
            })
            .collect()
    };
    let width = row_strings
        .iter()
        .map(|s| s.encode_utf16().count())
        .max()
        .unwrap_or(0);
    let mut units = vec![b' ' as u16; rows * width];
    for (r, text) in row_strings.iter().enumerate() {
        for (j, u) in text.encode_utf16().enumerate() {
            units[r + j * rows] = u;
        }
    }
    Value::Char(CharArray::from_column_major(
        Dims::matrix(rows, width),
        units,
    ))
}

fn num2str(value: &Value, _name: &str) -> Value {
    match value {
        Value::Char(a) => Value::Char(CharArray::row(&a.as_string())),
        Value::Double(a) => num2str_matrix(a.dims(), a.data(), None),
        other => Value::Char(CharArray::row(&display::format_value(
            other,
            display::Format::Short,
        ))),
    }
}

fn int2str(value: &Value) -> Value {
    let text = match value {
        Value::Char(a) => a.as_string(),
        Value::Double(a) => {
            let parts: Vec<String> = a
                .data()
                .iter()
                .map(|&x| format!("{}", x.round() as i64))
                .collect();
            parts.join("  ")
        }
        other => display::format_value(other, display::Format::Short),
    };
    Value::Char(CharArray::row(&text))
}

fn error_args(args: &[Value]) -> Result<(String, String), AdytumError> {
    match args {
        [] => Ok((String::new(), String::new())),
        [one] => {
            if let Value::Struct(st) = one {
                if let (Some(id_slot), Some(msg_slot)) =
                    (st.slot_of("identifier"), st.slot_of("message"))
                {
                    let field_text = |v: &Value| match v {
                        Value::Char(a) => a.as_string(),
                        Value::String(sa) => sa.data().first().cloned().unwrap_or_default(),
                        other => display::format_value(other, display::Format::Short),
                    };
                    let id = st.data().get(id_slot).map(field_text).unwrap_or_default();
                    let msg = st.data().get(msg_slot).map(field_text).unwrap_or_default();
                    return Ok((id, msg));
                }
            }
            let text = string_arg(one, "error")
                .unwrap_or_else(|_| display::format_value(one, display::Format::Short));
            Ok((String::new(), text))
        }
        [id, fmt, rest @ ..] => {
            let id_text = string_arg(id, "id")?;
            let fmt_text = string_arg(fmt, "error")?;
            let message = if rest.is_empty() {
                fmt_text
            } else {
                format_printf(&fmt_text, rest)?
            };
            Ok((id_text, message))
        }
    }
}

/// Formats a printf-style string with MATLAB format specifiers.
///
fn printf_numeric(v: &Value) -> f64 {
    match v {
        Value::Char(a) => a.data().first().copied().unwrap_or(0) as f64,
        Value::String(a) => a
            .data()
            .first()
            .and_then(|s| s.chars().next())
            .map(|c| c as u32 as f64)
            .unwrap_or(0.0),
        Value::Complex(c) => c.data().first().map(|z| z.re).unwrap_or(0.0),
        _ => v.as_f64().unwrap_or(0.0),
    }
}

/// MATLAB semantics: numeric/logical array arguments are consumed element by
/// element (column-major), and the format string is recycled until the data is
/// exhausted. `sprintf('%d', [1 2 3])` yields `"123"` and
/// `sprintf('%d\n', [1 2 3])` yields `"1\n2\n3\n"`.
fn unescape_printf_format(fmt: &str) -> String {
    let mut out = String::with_capacity(fmt.len());
    let mut it = fmt.chars().peekable();
    while let Some(ch) = it.next() {
        if ch == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('\\') => out.push('\\'),
                Some('a') => out.push('\u{7}'),
                Some('b') => out.push('\u{8}'),
                Some('f') => out.push('\u{c}'),
                Some('v') => out.push('\u{b}'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

/// Formats a `printf`/`sprintf` format string with MATLAB C-style escapes.
pub fn format_printf(fmt: &str, args: &[Value]) -> Result<String, AdytumError> {
    // MATLAB processes C-style escapes in the format string.
    let fmt = unescape_printf_format(fmt);
    // Flatten array arguments into a MATLAB data stream.
    let mut items: Vec<Value> = Vec::new();
    for a in args {
        match a {
            Value::Double(arr) if arr.numel() == 0 => {}
            Value::Complex(arr) if arr.numel() == 0 => {}
            Value::Logical(arr) if arr.numel() == 0 => {}
            Value::Single(arr) if arr.numel() == 0 => {}
            Value::Int(arr) if arr.numel() == 0 => {}
            Value::Double(arr) if arr.numel() > 1 => {
                for &x in arr.data() {
                    items.push(Value::scalar(x));
                }
            }
            Value::Single(arr) if arr.numel() > 1 => {
                for &x in arr.data() {
                    items.push(Value::scalar(x as f64));
                }
            }
            Value::Int(arr) if arr.numel() > 1 => {
                for &x in arr.data() {
                    items.push(Value::scalar(x as f64));
                }
            }
            Value::Complex(arr) if arr.numel() > 1 => {
                for &z in arr.data() {
                    items.push(Value::complex_scalar(z));
                }
            }
            Value::Logical(arr) if arr.numel() > 1 => {
                for &b in arr.data() {
                    items.push(Value::logical_scalar(b));
                }
            }
            Value::String(sa) if sa.numel() > 1 => {
                for t in sa.data() {
                    items.push(Value::String(adytum_core::StringArray::scalar(t.clone())));
                }
            }
            Value::Char(arr) if arr.numel() > 1 => {
                items.push(a.clone());
            }
            _ => items.push(a.clone()),
        }
    }
    let mut out = String::new();
    let mut index = 0usize;
    loop {
        let start_items = index;
        let mut exhausted = false;
        let mut chars = fmt.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch != '%' {
                out.push(ch);
                continue;
            }
            // Flags.
            let mut flags = String::new();
            while let Some(&c) = chars.peek() {
                if matches!(c, '-' | '+' | ' ' | '0' | '#') {
                    flags.push(c);
                    chars.next();
                } else {
                    break;
                }
            }
            let mut left_align = flags.contains('-');
            // Width.
            let mut width: usize = 0;
            if let Some(&c) = chars.peek() {
                if c == '*' {
                    chars.next();
                    let Some(v) = items.get(index).cloned() else {
                        exhausted = true;
                        break;
                    };
                    index += 1;
                    let n = printf_numeric(&v).round() as i64;
                    if n < 0 {
                        left_align = true;
                        width = (-n) as usize;
                    } else {
                        width = n as usize;
                    }
                } else {
                    let mut w = String::new();
                    while let Some(&c2) = chars.peek() {
                        if c2.is_ascii_digit() {
                            w.push(c2);
                            chars.next();
                        } else {
                            break;
                        }
                    }
                    width = w.parse().unwrap_or(0);
                }
            }
            // Precision.
            let mut precision: Option<usize> = None;
            if let Some(&c) = chars.peek() {
                if c == '.' {
                    chars.next();
                    if let Some(&c2) = chars.peek() {
                        if c2 == '*' {
                            chars.next();
                            let Some(v) = items.get(index).cloned() else {
                                exhausted = true;
                                break;
                            };
                            index += 1;
                            let n = printf_numeric(&v).round() as i64;
                            precision = Some(if n < 0 { 0 } else { n as usize });
                        } else {
                            let mut p = String::new();
                            while let Some(&c3) = chars.peek() {
                                if c3.is_ascii_digit() {
                                    p.push(c3);
                                    chars.next();
                                } else {
                                    break;
                                }
                            }
                            precision = Some(p.parse().unwrap_or(0));
                        }
                    } else {
                        precision = Some(0);
                    }
                }
            }
            let Some(conv) = chars.next() else {
                break;
            };
            if conv == '%' {
                out.push('%');
                continue;
            }
            if !matches!(
                conv,
                'd' | 'i' | 'u' | 'x' | 'X' | 'o' | 'f' | 'F' | 'g' | 'G' | 'e' | 'E' | 's' | 'c'
            ) {
                out.push('%');
                out.push(conv);
                continue;
            }
            let Some(v) = items.get(index).cloned() else {
                exhausted = true;
                break;
            };
            index += 1;
            let zero_pad = flags.contains('0') && !left_align;
            let plus = flags.contains('+');
            let space = flags.contains(' ');
            let alt = flags.contains('#');
            let body: String = match conv {
                'd' | 'i' | 'u' => {
                    // MATLAB: %d on a non-integer, NaN or Inf switches to a
                    // floating-point representation instead of truncating.
                    let raw = printf_numeric(&v);
                    if !raw.is_finite() {
                        let text = if raw.is_nan() { "NaN" } else { "Inf" };
                        let sign = if raw < 0.0 { "-" } else { "" };
                        let pad = width.saturating_sub(sign.len() + text.len());
                        if left_align {
                            format!("{sign}{text}{}", " ".repeat(pad))
                        } else {
                            format!("{}{sign}{text}", " ".repeat(pad))
                        }
                    } else if raw.fract() != 0.0 {
                        format!("{:e}", raw)
                    } else {
                        let n = raw.round() as i64;
                        let neg = n < 0;
                        let mag: u64 = if n == i64::MIN {
                            (i64::MAX as u64) + 1
                        } else {
                            n.unsigned_abs()
                        };
                        let mut digits = mag.to_string();
                        if let Some(p) = precision {
                            if digits.len() < p {
                                digits = format!("{}{}", "0".repeat(p - digits.len()), digits);
                            }
                        }
                        let sign = if neg {
                            "-"
                        } else if plus {
                            "+"
                        } else if space {
                            " "
                        } else {
                            ""
                        };
                        let pad = width.saturating_sub(sign.len() + digits.len());
                        if left_align {
                            format!("{sign}{digits}{}", " ".repeat(pad))
                        } else if zero_pad && precision.is_none() {
                            format!("{sign}{}{digits}", "0".repeat(pad))
                        } else {
                            format!("{}{sign}{digits}", " ".repeat(pad))
                        }
                    }
                }
                'x' | 'X' | 'o' => {
                    let n = printf_numeric(&v).round() as i64;
                    let mut digits = match conv {
                        'x' => format!("{:x}", n as u64),
                        'X' => format!("{:X}", n as u64),
                        _ => format!("{:o}", n as u64),
                    };
                    if let Some(p) = precision {
                        if digits.len() < p {
                            digits = format!("{}{}", "0".repeat(p - digits.len()), digits);
                        }
                    }
                    let prefix = if alt && n != 0 {
                        match conv {
                            'x' => "0x",
                            'X' => "0X",
                            _ => "0",
                        }
                        .to_string()
                    } else {
                        String::new()
                    };
                    let pad = width.saturating_sub(prefix.len() + digits.len());
                    if left_align {
                        format!("{prefix}{digits}{}", " ".repeat(pad))
                    } else if zero_pad {
                        format!("{prefix}{}{digits}", "0".repeat(pad))
                    } else {
                        format!("{}{prefix}{digits}", " ".repeat(pad))
                    }
                }
                'f' | 'F' | 'g' | 'G' | 'e' | 'E' => {
                    let x = printf_numeric(&v);
                    let prec = precision.unwrap_or(6);
                    let (sign, mut mag_body) = if x.is_nan() {
                        (String::new(), "NaN".to_string())
                    } else if x.is_infinite() {
                        let sg = if x < 0.0 {
                            "-"
                        } else if plus {
                            "+"
                        } else if space {
                            " "
                        } else {
                            ""
                        };
                        (sg.to_string(), "Inf".to_string())
                    } else {
                        let sg = if x < 0.0 {
                            "-"
                        } else if plus {
                            "+"
                        } else if space {
                            " "
                        } else {
                            ""
                        };
                        let mag = x.abs();
                        let body = match conv {
                            'e' | 'E' => c_style_exponent(mag, prec),
                            'g' | 'G' => format_significant(mag, prec.max(1)),
                            _ => format!("{mag:.prec$}"),
                        };
                        (sg.to_string(), body)
                    };
                    if conv == 'E' || conv == 'G' {
                        mag_body = mag_body.to_uppercase();
                    }
                    if alt
                        && !mag_body.contains('.')
                        && !mag_body.contains('e')
                        && !mag_body.contains('E')
                        && mag_body != "NaN"
                        && mag_body != "INF"
                    {
                        mag_body.push('.');
                    }
                    let pad = width.saturating_sub(sign.len() + mag_body.chars().count());
                    if left_align {
                        format!("{sign}{mag_body}{}", " ".repeat(pad))
                    } else if zero_pad {
                        format!("{sign}{}{mag_body}", "0".repeat(pad))
                    } else {
                        format!("{}{sign}{mag_body}", " ".repeat(pad))
                    }
                }
                's' => {
                    let text = match &v {
                        Value::Char(a) => a.as_string(),
                        Value::String(a) if a.numel() == 1 => {
                            a.data().first().cloned().unwrap_or_default()
                        }
                        Value::Double(_) | Value::Single(_) | Value::Int(_) | Value::Logical(_) => {
                            let code = printf_numeric(&v);
                            if !code.is_finite() {
                                display::format_value(&v, display::Format::Short)
                            } else {
                                char::from_u32((code as i64).clamp(0, 0x10FFFF) as u32)
                                    .unwrap_or('\0')
                                    .to_string()
                            }
                        }
                        other => display::format_value(other, display::Format::Short),
                    };
                    let text = if let Some(p) = precision {
                        text.chars().take(p).collect::<String>()
                    } else {
                        text
                    };
                    let pad = width.saturating_sub(text.chars().count());
                    if left_align {
                        format!("{text}{}", " ".repeat(pad))
                    } else {
                        format!("{}{text}", " ".repeat(pad))
                    }
                }
                'c' => {
                    let code = match &v {
                        Value::Char(a) => a.data().first().copied().unwrap_or(0) as u32,
                        Value::String(a) => a
                            .data()
                            .first()
                            .and_then(|s| s.chars().next())
                            .map(|c| c as u32)
                            .unwrap_or(0),
                        Value::Complex(c) => c.data().first().map(|z| z.re as u32).unwrap_or(0),
                        other => other.as_f64().unwrap_or(0.0) as u32,
                    };
                    let text = char::from_u32(code)
                        .map(|c| c.to_string())
                        .unwrap_or_default();
                    let pad = width.saturating_sub(text.chars().count());
                    if left_align {
                        format!("{text}{}", " ".repeat(pad))
                    } else {
                        format!("{}{text}", " ".repeat(pad))
                    }
                }
                _ => String::new(),
            };
            out.push_str(&body);
        }
        if exhausted || index >= items.len() || index == start_items {
            break;
        }
    }
    Ok(out)
}

/// C-style `%e` formatting: Rust emits `1.235e3`, C emits `1.235e+03`.
fn c_style_exponent(x: f64, prec: usize) -> String {
    let raw = format!("{x:.prec$e}");
    match raw.split_once('e') {
        Some((mantissa, exponent)) => {
            let exp: i32 = exponent.parse().unwrap_or(0);
            format!("{mantissa}e{exp:+03}")
        }
        None => raw,
    }
}

/// MATLAB `isequal` numeric equivalence: numeric, logical and char arrays
/// compare equal when sizes and numeric contents match regardless of class.
fn numeric_compare_parts(v: &Value) -> Option<(Dims, Vec<(f64, f64)>)> {
    match v {
        Value::Double(a) => Some((
            a.dims().clone(),
            a.data().iter().map(|&x| (x, 0.0)).collect(),
        )),
        Value::Complex(a) => Some((
            a.dims().clone(),
            a.data().iter().map(|z| (z.re, z.im)).collect(),
        )),
        Value::Single(a) => Some((
            a.dims().clone(),
            a.data().iter().map(|&x| (x as f64, 0.0)).collect(),
        )),
        Value::Int(a) => Some((
            a.dims().clone(),
            a.data().iter().map(|&x| (x as f64, 0.0)).collect(),
        )),
        Value::Logical(a) => Some((
            a.dims().clone(),
            a.data()
                .iter()
                .map(|&b| (if b { 1.0 } else { 0.0 }, 0.0))
                .collect(),
        )),
        Value::Char(a) => Some((
            a.dims().clone(),
            a.data().iter().map(|&u| (u as f64, 0.0)).collect(),
        )),
        _ => None,
    }
}

fn isequal_pair(a: &Value, b: &Value) -> bool {
    if a == b {
        return true;
    }
    if let (Some((da, va)), Some((db, vb))) = (numeric_compare_parts(a), numeric_compare_parts(b)) {
        if da.as_slice() != db.as_slice() || va.len() != vb.len() {
            return false;
        }
        return va
            .iter()
            .zip(vb.iter())
            .all(|((ar, ai), (br, bi))| ar == br && ai == bi);
    }
    false
}

/// Lightweight promotion check used by tests: returns the class name a binary
/// operation between `a` and `b` would produce.
pub fn promoted_class(a: &Value, b: &Value) -> &'static str {
    match promote_binary(a, b) {
        Promoted::Real => "double",
        Promoted::Complex => "double",
        Promoted::Single => "single",
        Promoted::Int(kind) => kind.class_name(),
        Promoted::Invalid => "double",
    }
}

/// Helper for tests and callers: builds a struct array from name/value pairs.
pub fn make_struct(pairs: Vec<(String, Value)>) -> Value {
    let fields: Vec<String> = pairs.iter().map(|(k, _)| k.clone()).collect();
    let data: Vec<Value> = pairs.into_iter().map(|(_, v)| v).collect();
    Value::Struct(StructArray::from_column_major(Dims::scalar(), fields, data))
}

#[cfg(test)]
mod tests {
    use super::*;
    use adytum_core::MException;

    #[test]
    fn constructors() {
        let z = call("zeros", &[Value::scalar(2.0), Value::scalar(3.0)], 1).unwrap();
        assert_eq!(z.values[0].dims().as_slice(), &[2, 3]);
        let e = call("eye", &[Value::scalar(2.0)], 1).unwrap();
        match &e.values[0] {
            Value::Double(a) => assert_eq!(a.data(), &[1.0, 0.0, 0.0, 1.0]),
            other => panic!("unexpected {:?}", other),
        }
        let l = call(
            "linspace",
            &[Value::scalar(1.0), Value::scalar(5.0), Value::scalar(5.0)],
            1,
        )
        .unwrap();
        match &l.values[0] {
            Value::Double(a) => assert_eq!(a.data(), &[1.0, 2.0, 3.0, 4.0, 5.0]),
            other => panic!("unexpected {:?}", other),
        }
    }

    fn cval(rows: usize, cols: usize, data: &[(f64, f64)]) -> Value {
        Value::Complex(ComplexArray::from_column_major(
            Dims::matrix(rows, cols),
            data.iter().map(|&(r, i)| Complex::new(r, i)).collect(),
        ))
    }

    fn cres(v: &Value) -> (f64, f64) {
        match v {
            Value::Complex(a) => {
                let z = a.data()[0];
                (z.re, z.im)
            }
            other => panic!("expected complex, got {:?}", other),
        }
    }

    #[test]
    fn complex_reductions_sum_prod_mean() {
        let v = cval(1, 2, &[(1.0, 2.0), (3.0, 0.0)]);
        let s = call("sum", std::slice::from_ref(&v), 1).unwrap();
        let (re, im) = cres(&s.values[0]);
        assert!((re - 4.0).abs() < 1e-12 && (im - 2.0).abs() < 1e-12);
        let s2 = call("sum", &[v.clone(), Value::scalar(2.0)], 1).unwrap();
        let (re, im) = cres(&s2.values[0]);
        assert!((re - 4.0).abs() < 1e-12 && (im - 2.0).abs() < 1e-12);
        let sall = call("sum", &[v.clone(), Value::Char(CharArray::row("all"))], 1).unwrap();
        let (re, im) = cres(&sall.values[0]);
        assert!((re - 4.0).abs() < 1e-12 && (im - 2.0).abs() < 1e-12);

        let p = cval(1, 2, &[(0.0, 1.0), (0.0, 1.0)]);
        let pr = call("prod", &[p], 1).unwrap();
        let (re, im) = cres(&pr.values[0]);
        assert!((re + 1.0).abs() < 1e-12 && im.abs() < 1e-12);

        let m = cval(1, 2, &[(1.0, 1.0), (3.0, 3.0)]);
        let mr = call("mean", &[m], 1).unwrap();
        let (re, im) = cres(&mr.values[0]);
        assert!((re - 2.0).abs() < 1e-12 && (im - 2.0).abs() < 1e-12);
    }

    #[test]
    fn complex_reductions_median_std_minmax_cum() {
        let m = cval(1, 3, &[(1.0, 3.0), (2.0, 1.0), (4.0, 2.0)]);
        let md = call("median", &[m], 1).unwrap();
        let (re, im) = cres(&md.values[0]);
        assert!((re - 1.0).abs() < 1e-12 && (im - 3.0).abs() < 1e-12);

        let v = cval(1, 2, &[(0.0, 1.0), (0.0, -1.0)]);
        let sd = call("std", std::slice::from_ref(&v), 1).unwrap();
        let x = sd.values[0].as_f64().unwrap();
        assert!((x - 2f64.sqrt()).abs() < 1e-12, "std = {x}");
        let vr = call("var", &[v], 1).unwrap();
        assert!((vr.values[0].as_f64().unwrap() - 2.0).abs() < 1e-12);

        let cs = cval(1, 2, &[(0.0, 1.0), (1.0, 0.0)]);
        let c1 = call("cumsum", &[cs], 1).unwrap();
        match &c1.values[0] {
            Value::Complex(a) => {
                assert!((a.data()[0].re).abs() < 1e-12 && (a.data()[0].im - 1.0).abs() < 1e-12);
                assert!(
                    (a.data()[1].re - 1.0).abs() < 1e-12 && (a.data()[1].im - 1.0).abs() < 1e-12
                );
            }
            other => panic!("expected complex cumsum {:?}", other),
        }
        let cp = cval(1, 2, &[(0.0, 1.0), (0.0, 1.0)]);
        let c2 = call("cumprod", &[cp], 1).unwrap();
        match &c2.values[0] {
            Value::Complex(a) => {
                assert!((a.data()[0].im - 1.0).abs() < 1e-12);
                assert!((a.data()[1].re + 1.0).abs() < 1e-12 && a.data()[1].im.abs() < 1e-12);
            }
            other => panic!("expected complex cumprod {:?}", other),
        }

        let mx = cval(1, 2, &[(1.0, 1.0), (3.0, 0.1)]);
        let (mval, _) = crate::minmax("max", std::slice::from_ref(&mx)).unwrap();
        let (re, im) = cres(&mval);
        assert!((re - 3.0).abs() < 1e-12 && (im - 0.1).abs() < 1e-12);
        let (mval2, _) = crate::minmax("min", &[cval(1, 2, &[(0.0, 1.0), (4.0, 0.0)])]).unwrap();
        let (re, im) = cres(&mval2);
        assert!(re.abs() < 1e-12 && (im - 1.0).abs() < 1e-12);

        let nm = call("norm", &[cval(1, 2, &[(3.0, 4.0), (0.0, 0.0)])], 1).unwrap();
        assert!((nm.values[0].as_f64().unwrap() - 5.0).abs() < 1e-12);
    }

    fn drow(data: &[f64]) -> Value {
        Value::Double(NumericArray::from_column_major(
            Dims::matrix(1, data.len()),
            data.to_vec(),
        ))
    }

    fn sflag(s: &str) -> Value {
        Value::Char(CharArray::row(s))
    }

    fn num1(name: &str, args: &[Value]) -> f64 {
        call(name, args, 1).unwrap().values[0].as_f64().unwrap()
    }

    #[test]
    fn omitnan_reductions_basic() {
        let v = drow(&[1.0, f64::NAN, 3.0]);
        assert!((num1("mean", &[v.clone(), sflag("omitnan")]) - 2.0).abs() < 1e-12);
        assert!((num1("median", &[v.clone(), sflag("omitnan")]) - 2.0).abs() < 1e-12);
        assert!((num1("sum", &[v.clone(), sflag("omitnan")]) - 4.0).abs() < 1e-12);
        assert!((num1("std", &[v.clone(), sflag("omitnan")]) - 2f64.sqrt()).abs() < 1e-12);
        assert!((num1("var", &[v.clone(), sflag("omitnan")]) - 2.0).abs() < 1e-12);
        let nn = drow(&[f64::NAN, f64::NAN]);
        assert_eq!(num1("sum", &[nn.clone(), sflag("omitnan")]), 0.0);
        assert!(num1("mean", &[nn.clone(), sflag("omitnan")]).is_nan());
        let one = drow(&[5.0, f64::NAN]);
        assert_eq!(num1("std", &[one, sflag("omitnan")]), 0.0);
        let m = drow(&[f64::NAN, 2.0, 1.0]);
        assert_eq!(num1("min", &[m.clone(), sflag("omitnan")]), 1.0);
        assert_eq!(num1("max", &[m.clone(), sflag("omitnan")]), 2.0);
        assert_eq!(num1("min", &[drow(&[1.0, 2.0])]), 1.0);
        // includenan keeps NaN
        assert!(num1("mean", &[v.clone(), sflag("includenan")]).is_nan());
        assert!(num1("min", &[m.clone(), sflag("includenan")]).is_nan());
        // unknown flag errors
        assert!(call("mean", &[v.clone(), sflag("bogus")], 1).is_err());
        // cumsum/cumprod reject flags
        assert!(call("cumsum", &[v.clone(), sflag("omitnan")], 1).is_err());
        assert!(call("cumprod", &[v, sflag("omitnan")], 1).is_err());
    }

    #[test]
    fn omitnan_reductions_2d_and_all() {
        // 2x2: columns [1;3] and [NaN;5]; column means are 2 and 5
        let m = Value::Double(NumericArray::from_column_major(
            Dims::matrix(2, 2),
            vec![1.0, 3.0, f64::NAN, 5.0],
        ));
        let r = call("mean", &[m.clone(), sflag("omitnan")], 1).unwrap();
        match &r.values[0] {
            Value::Double(a) => {
                assert_eq!(a.data().len(), 2);
                assert!((a.data()[0] - 2.0).abs() < 1e-12);
                assert!((a.data()[1] - 5.0).abs() < 1e-12);
            }
            other => panic!("unexpected {:?}", other),
        }
        let r2 = call(
            "mean",
            &[m.clone(), Value::scalar(2.0), sflag("omitnan")],
            1,
        )
        .unwrap();
        match &r2.values[0] {
            Value::Double(a) => {
                assert_eq!(a.data().len(), 2);
                assert!((a.data()[0] - 1.0).abs() < 1e-12);
                assert!((a.data()[1] - 4.0).abs() < 1e-12);
            }
            other => panic!("unexpected {:?}", other),
        }
        let all = num1("sum", &[m.clone(), sflag("all"), sflag("omitnan")]);
        assert!((all - 9.0).abs() < 1e-12);
        let all_mean = num1("mean", &[drow(&[1.0, 2.0, 3.0]), sflag("all")]);
        assert!((all_mean - 2.0).abs() < 1e-12);
        // complex omitnan
        let z = Value::Complex(ComplexArray::from_column_major(
            Dims::matrix(1, 3),
            vec![
                Complex::new(1.0, 1.0),
                Complex::new(f64::NAN, 0.0),
                Complex::new(3.0, 3.0),
            ],
        ));
        let r = call("mean", &[z, sflag("omitnan")], 1).unwrap();
        match &r.values[0] {
            Value::Complex(a) => {
                let v = a.data()[0];
                assert!((v - Complex::new(2.0, 2.0)).abs() < 1e-12);
            }
            other => panic!("unexpected {:?}", other),
        }
    }

    #[test]
    fn reductions_and_rounding() {
        let v = Value::Double(NumericArray::from_column_major(
            Dims::matrix(1, 4),
            vec![1.0, 2.0, 3.0, 4.0],
        ));
        let s = call("sum", std::slice::from_ref(&v), 1).unwrap();
        assert_eq!(s.values[0].as_f64(), Some(10.0));
        let r = call("round", &[Value::scalar(2.5)], 1).unwrap();
        assert_eq!(r.values[0].as_f64(), Some(3.0));
        let m = call("mod", &[Value::scalar(-1.0), Value::scalar(3.0)], 1).unwrap();
        assert_eq!(m.values[0].as_f64(), Some(2.0));
        let rm = call("rem", &[Value::scalar(-1.0), Value::scalar(3.0)], 1).unwrap();
        assert_eq!(rm.values[0].as_f64(), Some(-1.0));
    }

    #[test]
    fn sprintf_and_num2str() {
        let fmt = Value::Char(CharArray::row("%d-%s %.2f%%"));
        let args = vec![
            fmt,
            Value::scalar(4.0),
            Value::Char(CharArray::row("x")),
            Value::scalar(1.5),
        ];
        let out = call("sprintf", &args, 1).unwrap();
        match &out.values[0] {
            Value::Char(a) => assert_eq!(a.as_string(), "4-x 1.50%"),
            other => panic!("unexpected {:?}", other),
        }
        let n = call("num2str", &[Value::scalar(42.0)], 1).unwrap();
        match &n.values[0] {
            Value::Char(a) => assert_eq!(a.as_string(), "42"),
            other => panic!("unexpected {:?}", other),
        }
    }

    #[test]
    fn size_multi_output() {
        let a = Value::Double(NumericArray::zeros(Dims::matrix(2, 3)));
        let out = call("size", &[a], 2).unwrap();
        assert_eq!(out.values.len(), 2);
        assert_eq!(out.values[0].as_f64(), Some(2.0));
        assert_eq!(out.values[1].as_f64(), Some(3.0));
    }

    #[test]
    fn error_builtin_returns_runtime_error() {
        let err = call("error", &[Value::Char(CharArray::row("boom"))], 0).unwrap_err();
        assert!(err.to_string().contains("boom"));
    }

    #[test]
    fn message_type_is_exported() {
        let ex = MException::new("Adytum:X", "y");
        assert_eq!(ex.identifier, "Adytum:X");
    }
}
