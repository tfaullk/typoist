/*


████████╗██╗   ██╗██████╗  ██████╗ ██╗███████╗████████╗
╚══██╔══╝╚██╗ ██╔╝██╔══██╗██╔═══██╗██║██╔════╝╚══██╔══╝
   ██║    ╚████╔╝ ██████╔╝██║   ██║██║███████╗   ██║
   ██║     ╚██╔╝  ██╔═══╝ ██║   ██║██║╚════██║   ██║    
   ██║      ██║   ██║     ╚██████╔╝██║███████║   ██║    
   ╚═╝      ╚═╝   ╚═╝      ╚═════╝ ╚═╝╚══════╝   ╚═╝       

Made with ♥ by tfaullk

*/

pub mod stats;
pub mod steno;
pub mod test;

pub use steno::{StenoPrompt, StenoStatus, StenoTest};
pub use test::{CharState, TestMode, TestStatus, TypingTest};
