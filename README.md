# examples.rs
Learn Rust through examples

### Rust I - Fundamentals
* 01 - **[modules and crates](./01_Fundamentals/01_modules_crates/src)**
* 02 - **[custom data types](./01_Fundamentals/02_own_data_types/src)**
  > [1._tuples](./01_Fundamentals/02_own_data_types/src/_1_tuples.rs)
 · [2._enums](./01_Fundamentals/02_own_data_types/src/_2_enums.rs)
 · [3._structures](./01_Fundamentals/02_own_data_types/src/_3_structures.rs)
 · [4._data_type_conversion](./01_Fundamentals/02_own_data_types/src/_4_data_type_convesion.rs)
 · [5._operators_overloading](./01_Fundamentals/02_own_data_types/src/_5_operators_overloading.rs)
* 03 - **[pattern matching](./01_Fundamentals/03_pattern_matching/src)**
  > [1._matching_numbers](./01_Fundamentals/03_pattern_matching/src/matching_numbers.rs)
 · [2._matching_tuples](./01_Fundamentals/03_pattern_matching/src/matching_tuples.rs)
 · [3._matching_enums](./01_Fundamentals/03_pattern_matching/src/matching_enums.rs)
 · [4._matching_structures](./01_Fundamentals/03_pattern_matching/src/matching_structures.rs)
 · [5._matching_with_guards](./01_Fundamentals/03_pattern_matching/src/matching_with_guards.rs)
 · [6. while let](./01_Fundamentals/03_pattern_matching/src/while_let.rs)
* 04 - **[error handling](./01_Fundamentals/04_error_handling/src)**
  > [1._option](./01_Fundamentals/04_error_handling/src/option.rs)
 · [2._result](./01_Fundamentals/04_error_handling/src/result.rs)
 · [3._custom_error](./01_Fundamentals/04_error_handling/src/custom.rs)
 · [4._custom_error_conversion](./01_Fundamentals/04_error_handling/src/custom_conversion.rs)
 · [5._custom_multiple_errors](./01_Fundamentals/04_error_handling/src/custom_multierror.rs)
* 05 - **[traits and generics](./01_Fundamentals/05_traits_and_generics/src)**
  > [1._simple_trait](./01_Fundamentals/05_traits_and_generics/src/simple_trait.rs)
 · [2._simple_generic](./01_Fundamentals/05_traits_and_generics/src/simple_generic.rs)
 · [3._generic_with_trait](./01_Fundamentals/05_traits_and_generics/src/generic_with_trait.rs)
* 06 - **[input/output](./01_Fundamentals/06_std_input_output/src)**
  > [1._file](./01_Fundamentals/06_std_input_output/src/file.rs)
 · [2._io_read/write](./01_Fundamentals/06_std_input_output/src/io_read_io_write.rs)
* 07 - **[STD strings and parsing](./01_Fundamentals/07_std_strings_and_parsing/src)**
  > [1._basic_strings](./01_Fundamentals/07_std_strings_and_parsing/src/base.rs)
 · [2._parsing](./01_Fundamentals/07_std_strings_and_parsing/src/parse.rs)
* 08 - **[STD containers](./01_Fundamentals/08_std_containers/src)**
  > [1._array](./01_Fundamentals/08_std_containers/src/_1_array.rs)
 · [2._vector](./01_Fundamentals/08_std_containers/src/_2_vector.rs)
 · [3._queue](./01_Fundamentals/08_std_containers/src/_3_vec_deque.rs)
 · [3._hash_map](./01_Fundamentals/08_std_containers/src/_4_hash_map.rs)
 · [4._hash_set](./01_Fundamentals/08_std_containers/src/_5_hash_set.rs)
 · [5._binary_tree_map](./01_Fundamentals/08_std_containers/src/_6_btree_map.rs)
 · [6._binary_tree_set](./01_Fundamentals/08_std_containers/src/_7_btree_set.rs)
 · [7._linked_list](./01_Fundamentals/08_std_containers/src/_8_linked_list.rs)
* 09 - **[closures](./01_Fundamentals/09_closures/src)**
* 10 - **[STD iterators](./01_Fundamentals/10_std_iterators/src)**
  > [1._basic_iteration](./01_Fundamentals/10_std_iterators/src/_1_basic_iteration.rs)
 · [2._modification](./01_Fundamentals/10_std_iterators/src/_2_modification.rs)
 · [3._filtering_and_searching](./01_Fundamentals/10_std_iterators/src/_3_filtering_and_searching.rs)
 · [4._accumulation](./01_Fundamentals/10_std_iterators/src/_4_accumulation.rs)
* 11 - **[STD slice algorithms](./01_Fundamentals/11_std_slice_algorithms/src)**
  > [1._sorting](./01_Fundamentals/11_std_slice_algorithms/src/_1_sorting.rs)
 · [2._searching](./01_Fundamentals/11_std_slice_algorithms/src/_2_searching.rs)
 · [3._filling](./01_Fundamentals/11_std_slice_algorithms/src/_3_filling.rs)
 · [4._swapping](./01_Fundamentals/11_std_slice_algorithms/src/_4_swapping.rs)
 · [5._chunking](./01_Fundamentals/11_std_slice_algorithms/src/_5_chunking.rs)
 · [6._splitting](./01_Fundamentals/11_std_slice_algorithms/src/_6_splitting.rs)
 · [7._deduplication](./01_Fundamentals/11_std_slice_algorithms/src/_7_deduplicaion.rs)
 · [8._comparing](./01_Fundamentals/11_std_slice_algorithms/src/_8_comparing.rs)
 · [9._partitioning](./01_Fundamentals/11_std_slice_algorithms/src/_9_partitioning.rs)
* 12 - **[STD smart pointers](./01_Fundamentals/12_std_smart_pointers/src)**
  > [1._box_simple](./01_Fundamentals/12_std_smart_pointers/src/_1_box_simple.rs)
 · [2._box_recursive](./01_Fundamentals/12_std_smart_pointers/src/_2_box_recursion.rs)
 · [3._box_dynamic_polymorphism](./01_Fundamentals/12_std_smart_pointers/src/_3_box_dynamic_polymorphism.rs)
 · [4._rc_shared_data](./01_Fundamentals/12_std_smart_pointers/src/_4_rc_shared_data.rs)
 · [5._rc_refcell_and_shared_mutable_objects](./01_Fundamentals/12_std_smart_pointers/src/_5_rc_refcell_shared_mutable_objects.rs)
 · [6._rc_weak_and_parent/child](./01_Fundamentals/12_std_smart_pointers/src/_6_rc_weak_parent_child.rs)
 · [7._rc_exclusive_mutable_access](./01_Fundamentals/12_std_smart_pointers/src/_7_rc_exclusive_mutable_access.rs)
 · [8._rc_copy-on-write](./01_Fundamentals/12_std_smart_pointers/src/_8_rc_copy_on_write.rs)
* 13 - **[STD multithreading](./01_Fundamentals/13_std_multithreading/src)**
  > [1._thread_creation](./01_Fundamentals/13_std_multithreading/src/_1_create_thread.rs)
 · [2._moving_data_to_thread](./01_Fundamentals/13_std_multithreading/src/_2_moving_data_to_thread.rs)
 · [3._return_data_from_thread](./01_Fundamentals/13_std_multithreading/src/_3_return_data_from_thread.rs)
 · [4._multiple_threads](./01_Fundamentals/13_std_multithreading/src/_4_multiple_threads.rs)
 · [5._sharing_readonly_data](./01_Fundamentals/13_std_multithreading/src/_5_sharing_data_with_arc.rs)
 · [6._sharing_mutable_data](./01_Fundamentals/13_std_multithreading/src/_6_sharing_mutable_data.rs)
 · [7._atomic_variables](./01_Fundamentals/13_std_multithreading/src/_7_atomic_variables.rs)
 · [8._barrier](./01_Fundamentals/13_std_multithreading/src/_8_barrier.rs)
 · [9._scoped_threads](./01_Fundamentals/13_std_multithreading/src/_9_scoped_threads.rs)
 · [10._communication_via_channels](./01_Fundamentals/13_std_multithreading/src/_10_communication_via_channels.rs)
 · [11._producer/consumer](./01_Fundamentals/13_std_multithreading/src/_11_producer_consumer.rs)
 · [12._thread pool](./01_Fundamentals/13_std_multithreading/src/_12_thread_pool.rs)
 · [13._semaphore](./01_Fundamentals/13_std_multithreading/src/_13_semaphore.rs)
* 14 - **[STD networking](./01_Fundamentals/14_std_networking/src)**
  > [1._TCP_with_single_client](./01_Fundamentals/14_std_networking/src/tcp.rs)
 · [2._TCP_with_multiple_clients](./01_Fundamentals/14_std_networking/src/tcp_multi.rs)
 · [3._UDP](./01_Fundamentals/14_std_networking/src/udp.rs)
* 15 - **[testing](./01_Fundamentals/15_testing/src)**
  > [1._simple_unit_test](./01_Fundamentals/15_testing/lib_db_with_unit_tests/src/user.rs)
 · [2._simple_integration_test](./01_Fundamentals/15_testing/lib_calc_with_inegration_tests/tests/calc_tests.rs)
