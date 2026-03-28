pub struct Image {
    pub width: usize,
    pub height: usize,
    pub data: Vec<u8>
}

impl Image {
    pub fn new(width: usize, height: usize) -> Self {
        Self { data: vec![0; width * height * 4], width, height }
    }

    pub fn from(data: &[u8], width: usize, height: usize) -> Self {
        Self { data: data.to_vec(), width, height }
    }
}
