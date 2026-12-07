#[derive(Debug)]
struct Str1 {
    data_i: i32,
}

#[derive(Debug)]
struct Str2 {
    data_s: String,
}

impl From<&Str1> for Str2 {
    fn from(s1: &Str1) -> Self {
        Str2 {
            data_s: s1.data_i.to_string(),
        }
    }
}

pub fn run() -> bool {
    let mut s1: Str1 = Str1 { data_i: 10 };
    let mut s2: Str2 = Str2 {
        data_s: "25".to_string(),
    };

    println!("{:?}, {:?}", s1.data_i, s2.data_s);

    s2 = (&s1).into();

    println!("{:?}, {:?}", s1.data_i, s2.data_s);

    s1.data_i = 12345;
    s2 = Str2::from(&s1);

    println!("{:?}, {:?}", s1.data_i, s2.data_s);

    true
}
