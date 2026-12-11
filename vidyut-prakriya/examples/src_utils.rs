use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use vidyut_prakriya::{Dhatupatha, Error};

fn find_git_dir_manually(start_path: &Path) -> Option<PathBuf> {
    let mut current_path = start_path.to_owned();

    loop {
        // Check if ".git" exists in the current directory
        let git_path = current_path.join(".git");
        if fs::metadata(&git_path).is_ok() {
            // It exists, return the path
            return Some(git_path);
        }

        // Check if the current directory is the root of the filesystem
        if !current_path.pop() {
            // Reached the root directory without finding .git
            return None;
        }
    }
}

pub fn find_src_root() -> Option<PathBuf> {
    match env::current_exe() {
        Ok(mut exe_path) => {
            // Get the directory containing the executable
            exe_path.pop();

            return match find_git_dir_manually(&exe_path) {
                Some(mut git_dir) => {
                    println!(".git directory found at: {}", git_dir.display());
                    git_dir.pop();
                    Some(git_dir)
                }
                None => {
                    println!("Could not find .git directory in the path hierarchy.");
                    None
                }
            };
        }
        Err(e) => eprintln!("Failed to get current exe path: {}", e),
    }
    None
}

/// Loads the dhatupatha from `vidyut-prakriya/data` under `source_root`. If `extra_dhatus` is set,
/// the dhatus in `extra-dhatus.tsv` are included as well.
#[allow(dead_code)]
pub fn load_dhatupatha(source_root: &Path, extra_dhatus: bool) -> Result<Dhatupatha, Error> {
    let data = source_root.join("vidyut-prakriya/data");
    let path = data.join("dhatupatha.tsv");
    if extra_dhatus {
        Dhatupatha::from_path_with_extras(path, data.join("extra-dhatus.tsv"))
    } else {
        Dhatupatha::from_path(path)
    }
}

// Dummy
#[allow(dead_code)]
fn main() {}
