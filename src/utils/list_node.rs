#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}
pub trait VecToLinkedList<T> {
    fn to_linked_list(self) -> Option<Box<ListNode>>;
}

impl VecToLinkedList<i32> for Vec<i32> {
    fn to_linked_list(self) -> Option<Box<ListNode>> {
        let mut curr = None;
        for value in self.into_iter().rev() {
            let mut new_node = ListNode::new(value);
            new_node.next = curr;
            curr = Some(Box::new(new_node));
        }
        curr
    }
}
