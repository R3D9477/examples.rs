mod _10_communication_via_channels;
mod _11_producer_consumer;
mod _12_thread_pool;
mod _13_semaphore;
mod _1_create_thread;
mod _2_moving_data_to_thread;
mod _3_return_data_from_thread;
mod _4_multiple_threads;
mod _5_sharing_data_with_arc;
mod _6_sharing_mutable_data;
mod _7_atomic_variables;
mod _8_barrier;
mod _9_scoped_threads;

fn main() {
    _1_create_thread::run();
    _2_moving_data_to_thread::run();
    _3_return_data_from_thread::run();
    _4_multiple_threads::run();
    _5_sharing_data_with_arc::run();
    _6_sharing_mutable_data::run();
    _7_atomic_variables::run();
    _8_barrier::run();
    _9_scoped_threads::run();
    _10_communication_via_channels::run();
    _11_producer_consumer::run();
    _12_thread_pool::run();
    _13_semaphore::run();
}
