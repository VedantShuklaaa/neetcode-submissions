impl Solution {
    pub fn trap(height: Vec<i32>) -> i32 {
        let mut low = 0;
        let mut high = height.len() - 1;

        let mut left_max = 0;
        let mut right_max = 0;
        let mut max_water = 0;

        while low < high {
            if height[low] < height[high] {
                left_max = left_max.max(height[low]);
                max_water += left_max - height[low];
                low += 1;
            } else {
                left_max = left_max.max(height[high]);
                max_water += left_max - height[high];
                high -= 1;
            }
        }

        max_water
    }
}
