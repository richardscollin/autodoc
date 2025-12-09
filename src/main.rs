use std::path::Path;

use mdbook_driver::MDBook;
use mdbook_summary::{Link, SectionNumber, Summary, SummaryItem};

fn main() -> Result<(), String> {
    let doc_dir = "doc";
    let output_dir = "target/autodoc/book";

    let mut config = mdbook_core::config::Config::default();
    config.book.src = doc_dir.into();
    config.build.build_dir = output_dir.into();
    let summary = Summary::try_from(build_tree(doc_dir)?)?;

    let book =
        MDBook::load_with_config_and_summary(".", config, summary).map_err(|e| e.to_string())?;

    book.build().map_err(|e| e.to_string())?;

    let full_path = std::fs::canonicalize(output_dir).map_err(|e| e.to_string())?;
    println!("Book built successfully in: {}", full_path.display());
    _ = open::that(full_path.join("index.html"));

    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileTreeNode {
    File(String),
    Directory {
        name: String,
        children: Vec<FileTreeNode>,
    },
}

impl FileTreeNode {
    pub fn children(&self) -> &[FileTreeNode] {
        match self {
            FileTreeNode::Directory { children, .. } => children,
            _ => &[],
        }
    }

    fn has_index_file(children: &[FileTreeNode]) -> bool {
        children.iter().any(|node| node.is_index())
    }

    fn is_index(&self) -> bool {
        matches!(self, FileTreeNode::File(name) if name == "index.md")
    }
}

fn build_tree<P: AsRef<Path>>(path: P) -> Result<FileTreeNode, String> {
    let dir_name = path
        .as_ref()
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| ".".to_string());

    let mut entries: Vec<_> = std::fs::read_dir(path)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.file_name()
                .to_str()
                .map(|n| !n.starts_with('.'))
                .unwrap_or_default()
        })
        .collect();

    entries.sort_by_key(|e| {
        let name = e.file_name();
        let name = name.as_os_str().to_string_lossy();
        let (prefix, remaining) = extract_numeric_prefix(&name);
        (prefix.is_none(), prefix.unwrap_or(0), remaining.to_string())
    });

    let children = entries
        .into_iter()
        .filter_map(|entry| {
            let entry_path = entry.path();
            let entry_name = entry.file_name().to_str()?.to_string();

            if entry_path.is_dir() && !should_skip_dir(&entry_name) {
                build_tree(&entry_path)
                    .ok()
                    .filter(|n| !n.children().is_empty())
            } else if entry_path.extension().is_some_and(|ext| ext == "md") {
                Some(FileTreeNode::File(entry_name))
            } else {
                None
            }
        })
        .collect();

    Ok(FileTreeNode::Directory {
        name: dir_name,
        children,
    })
}

fn build_summary_items(
    nodes: &[FileTreeNode],
    parent_path: &str,
    mut section_num: Vec<u32>,
) -> Result<Vec<SummaryItem>, String> {
    let mut items = Vec::new();

    for (index, node) in nodes.iter().enumerate() {
        *section_num.last_mut().unwrap() = (index + 1) as u32;

        match node {
            FileTreeNode::File(name) => {
                let mut link = Link::new(deslugify_title(name), join_path(parent_path, name));
                link.number = Some(SectionNumber::new(section_num.clone()));
                items.push(SummaryItem::Link(link));
            }
            FileTreeNode::Directory { name, children } => {
                let current_path = join_path(parent_path, name);

                if FileTreeNode::has_index_file(children) {
                    let index_path = format!("{}/index.md", current_path);
                    let filtered: Vec<_> =
                        children.iter().filter(|n| !n.is_index()).cloned().collect();

                    let mut nested_section = section_num.clone();
                    nested_section.push(0);

                    let mut link = Link::new(deslugify_title(name), &index_path);
                    link.number = Some(SectionNumber::new(section_num.clone()));
                    link.nested_items =
                        build_summary_items(&filtered, &current_path, nested_section)?;
                    items.push(SummaryItem::Link(link));
                } else {
                    items.extend(build_summary_items(
                        children,
                        &current_path,
                        section_num.clone(),
                    )?);
                }
            }
        }
    }

    Ok(items)
}

impl TryFrom<FileTreeNode> for Summary {
    type Error = String;

    fn try_from(root: FileTreeNode) -> Result<Self, Self::Error> {
        let children = root.children();

        let prefix_chapters = if FileTreeNode::has_index_file(children) {
            vec![SummaryItem::Link(Link::new(
                deslugify_title("index.md"),
                "index.md",
            ))]
        } else {
            Vec::new()
        };

        let filtered: Vec<_> = children.iter().filter(|n| !n.is_index()).cloned().collect();

        let mut summary = Summary::default();
        summary.prefix_chapters = prefix_chapters;
        summary.numbered_chapters = build_summary_items(&filtered, "", vec![1])?;
        Ok(summary)
    }
}

fn join_path(base: &str, name: &str) -> String {
    match base {
        "" => name.to_string(),
        _ => format!("{}/{}", base, name),
    }
}

fn extract_numeric_prefix(name: &str) -> (Option<u32>, &str) {
    let prefix_len = name.chars().take_while(|c| c.is_ascii_digit()).count();
    if prefix_len == 0 {
        (None, name)
    } else {
        (name[..prefix_len].parse().ok(), &name[prefix_len..])
    }
}

fn should_skip_dir(name: &str) -> bool {
    matches!(
        name.to_lowercase().as_str(),
        "target" | "build" | "dist" | "node_modules" | ".git" | ".svn"
    )
}

fn deslugify_title(name: &str) -> String {
    let text = name
        .strip_suffix(".md")
        .unwrap_or(name)
        .chars()
        .skip_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .trim_start_matches(|c: char| !c.is_alphanumeric())
        .replace(['-', '_'], " ");

    match text.chars().next() {
        Some(first) => first.to_uppercase().collect::<String>() + &text[first.len_utf8()..],
        None => text,
    }
}
