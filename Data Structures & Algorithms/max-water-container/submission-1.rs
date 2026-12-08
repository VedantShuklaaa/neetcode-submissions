impl Solution {
    pub fn max_area(heights: Vec<i32>) -> i32 {
        let mut low = 0;
        let mut high = heights.len() - 1;

        let mut ans = i32::MIN;
        while low < high {
            let height = heights[low].min(heights[high]); 
            let width = (high - low) as i32;
            let area = height * width;
            ans = ans.max(area);

            if heights[low] < heights[high] {
                low += 1;
            }else {
                high -= 1;
            }
        }

        ans
    }
}
