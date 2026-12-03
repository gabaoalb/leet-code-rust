use crate::utils::list_node::ListNode;

pub struct Solution;

impl Solution {
    /// Adds digits from least to most significant, treating missing digits as zero.
    /// Passes the carry to the next recursive call and builds the result as the calls return.
    ///
    /// Time is O(max(m, n)), where m and n are the input list lengths.
    /// Auxiliary space is O(max(m, n)) for the call stack, excluding the output list.
    pub fn add_two_numbers_recursive(
        l1: Option<Box<ListNode>>,
        l2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        fn add(
            l1: Option<Box<ListNode>>,
            l2: Option<Box<ListNode>>,
            carry: i32,
        ) -> Option<Box<ListNode>> {
            match (l1, l2, carry) {
                (None, None, 0) => None,
                (l1, l2, carry) => {
                    let val1 = l1.as_ref().map_or(0, |node| node.val);
                    let val2 = l2.as_ref().map_or(0, |node| node.val);
                    let sum = val1 + val2 + carry;
                    let next = add(
                        l1.and_then(|node| node.next),
                        l2.and_then(|node| node.next),
                        sum / 10,
                    );
                    Some(Box::new(ListNode {
                        val: sum % 10,
                        next,
                    }))
                }
            }
        }

        add(l1, l2, 0)
    }

    /// Walks both lists from least to most significant, treating missing digits as zero.
    /// Appends each result digit and keeps going until both lists and the carry are exhausted.
    ///
    /// Time is O(max(m, n)), where m and n are the input list lengths.
    /// Auxiliary space is O(1), excluding the output list.
    pub fn add_two_numbers_iterative(
        l1: Option<Box<ListNode>>,
        l2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        let mut head = ListNode::new(0);
        let mut current = &mut head;
        let mut carry = 0;

        let (mut l1, mut l2) = (l1, l2);

        while l1.is_some() || l2.is_some() || carry != 0 {
            let (val1, val2) = (
                l1.as_ref().map_or(0, |node| node.val),
                l2.as_ref().map_or(0, |node| node.val),
            );
            let sum = val1 + val2 + carry;
            carry = sum / 10;
            let new_node = Box::new(ListNode::new(sum % 10));
            current.next = Some(new_node);
            current = current.next.as_mut().unwrap();
            if let Some(node) = l1 {
                l1 = node.next;
            }
            if let Some(node) = l2 {
                l2 = node.next;
            }
        }

        head.next
    }
}
