;;; teacher.el --- Fixed teacher for the buffer experiment -*- lexical-binding: t; -*-
(require 'json)
;; Private task key. The learner receives only observations.
(defconst lab-priors
  [[forward-char] [backward-char] [beginning-of-line] [end-of-line]
   [forward-word] [backward-word] [forward-line] [back-to-indentation]
   [(skip-chars-forward " \t")] [(skip-chars-backward " \t")]])
(defconst lab-hidden
  [[forward-word forward-word]
   [backward-word backward-word]
   [beginning-of-line forward-word]
   [end-of-line backward-word]
   [forward-line back-to-indentation]
   [forward-word (skip-chars-forward " \t")]
   [backward-word (skip-chars-backward " \t")]
   [forward-word backward-word]
   [forward-line back-to-indentation forward-word]
   [end-of-line backward-word backward-word]
   [beginning-of-line forward-word forward-word]
   [forward-line forward-line back-to-indentation forward-word]
   [forward-sentence] [backward-sentence] [forward-paragraph] [backward-paragraph]
   [forward-sexp] [backward-sexp] [forward-list] [backward-list]])
(defun lab-one (task pos)
  (goto-char (1+ pos))
  (condition-case nil
      (mapc (lambda (step)
              (if (symbolp step) (funcall step) (apply (car step) (cdr step))))
            task)
    ((beginning-of-buffer end-of-buffer scan-error) nil))
  (1- (point)))
(let* ((request (json-parse-string (read-string "") :array-type 'list))
       (set (if (equal (car request) "prior") lab-priors lab-hidden))
       (ids (cadr request)))
  (dolist (state (caddr request))
    (with-temp-buffer
      (fundamental-mode)
      (insert (car state))
      (princ (mapconcat (lambda (id) (number-to-string
                          (lab-one (aref set id) (cadr state)))) (or ids (list (caddr state))) " "))
      (princ "\n"))))
