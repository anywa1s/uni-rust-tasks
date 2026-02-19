#![forbid(unsafe_code)]

pub fn majority_element(nums: Vec<i32>) -> i32 {
    let mut major_element = nums[0];
    let mut count = 0;

    for num in nums.iter() {
        if count == 0 {
            major_element = *num;
            count = 1;
        } else if *num == major_element {
            count += 1;
        } else {
            count -= 1;
        }
    }

    major_element
}