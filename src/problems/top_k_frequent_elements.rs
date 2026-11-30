use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;

pub struct Solution;

impl Solution {
    /// Ordena as frequências e corta os `k` primeiros.
    /// Saída: frequência decrescente, desempate pelo menor elemento.
    pub fn top_k_frequent(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let freq_map: HashMap<i32, i32> = nums.iter().fold(HashMap::new(), |mut map, num| {
            *map.entry(*num).or_insert(0i32) += 1;
            map
        });
        let mut freq_vec: Vec<(i32, i32)> = freq_map.into_iter().collect();
        freq_vec.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        freq_vec
            .iter()
            .take(k as usize)
            .map(|&(num, _)| num)
            .collect()
    }

    /// Min-heap de tamanho `k`.
    /// Saída: frequência decrescente, desempate pelo menor elemento.
    pub fn top_k_frequent_min_heap(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let freq_map: HashMap<i32, i32> = nums.iter().fold(HashMap::new(), |mut map, num| {
            *map.entry(*num).or_insert(0i32) += 1;
            map
        });

        // `Reverse` aninhado no segundo campo: a heap é mínima pela frequência
        // (para descartar o menos frequente), mas máxima pelo valor, de modo
        // que um empate descarte o maior elemento e preserve o menor.
        let mut heap = BinaryHeap::new();
        for (&num, &freq) in &freq_map {
            heap.push(Reverse((freq, Reverse(num))));
            if heap.len() > k as usize {
                heap.pop();
            }
        }

        // `into_sorted_vec` emite os `Reverse` em ordem crescente, ou seja
        // `(freq, Reverse(num))` decrescente: frequência maior primeiro e,
        // no empate, `Reverse(num)` decrescente => `num` crescente.
        heap.into_sorted_vec()
            .into_iter()
            .map(|Reverse((_, Reverse(num)))| num)
            .collect()
    }

    /// Agrupa os elementos em buckets por frequência.
    /// Saída: frequência decrescente, desempate pelo menor elemento.
    pub fn top_k_frequent_bucket_sort(nums: Vec<i32>, k: i32) -> Vec<i32> {
        let freq_map: HashMap<i32, i32> = nums.iter().fold(HashMap::new(), |mut map, &num| {
            *map.entry(num).or_insert(0) += 1;
            map
        });

        let mut buckets: Vec<Vec<i32>> = vec![Vec::new(); nums.len() + 1];
        for (&num, &freq) in &freq_map {
            buckets[freq as usize].push(num);
        }

        let mut result = Vec::new();
        for bucket in buckets.iter_mut().rev() {
            bucket.sort_unstable();
            for &num in bucket.iter() {
                result.push(num);
                if result.len() == k as usize {
                    return result;
                }
            }
        }

        result
    }
}
