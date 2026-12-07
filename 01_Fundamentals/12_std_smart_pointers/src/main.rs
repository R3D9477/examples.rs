/*
    Rust type	    Rough C++ analogy	    Purpose
    Box<T>	        std::unique_ptr<T>	    Heap allocation, single ownership
    Rc<T>	        std::shared_ptr<T>	    Shared ownership, single-threaded
    Arc<T>	        std::shared_ptr<T>	    Shared ownership, thread-safe reference counting
    Weak<T>	        std::weak_ptr<T>	    Non-owning reference
    RefCell<T>	    No direct equivalent	Runtime borrow checking
    Cell<T>	        No direct equivalent	Interior mutability for Copy values
    Mutex<T>	    std::mutex	            Thread-safe exclusive access
    RwLock<T>	    std::shared_mutex	    Thread-safe shared/exclusive access
*/

mod _1_box_simple;
mod _2_box_recursion;
mod _3_box_dynamic_polymorphism;
mod _4_rc_shared_data;
mod _5_rc_refcell_shared_mutable_objects;
mod _6_rc_weak_parent_child;
mod _7_rc_exclusive_mutable_access;
mod _8_rc_copy_on_write;

fn main() {
    _1_box_simple::run();
    _2_box_recursion::run();
    _3_box_dynamic_polymorphism::run();
    _4_rc_shared_data::run();
    _5_rc_refcell_shared_mutable_objects::run();
    _6_rc_weak_parent_child::run();
    _7_rc_exclusive_mutable_access::run();
    _8_rc_copy_on_write::run();
}
